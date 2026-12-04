//! Contenedor ciego, autenticado y verificable sin conexión; nunca abre bases de apps.
use bip39::{Language, Mnemonic};
use chacha20poly1305::{
    KeyInit, XChaCha20Poly1305, XNonce,
    aead::{Aead, Payload},
};
use hkdf::Hkdf;
use sha2::{Digest, Sha256};
use std::{
    fs::{File, OpenOptions},
    io::{Read, Write},
    path::Path,
};
use zeroize::Zeroizing;

const MAGIC: &[u8; 8] = b"NBBKUP01";
const BLOCK: usize = 1024 * 1024;
const MAX_BYTES: u64 = 1024 * 1024 * 1024 * 1024;
#[derive(Debug, thiserror::Error)]
/// Fallos de autenticación, formato, custodia o destino del contenedor local.
pub enum Error {
    #[error("BACKUP_MNEMONIC_INVALID")]
    Mnemonic,
    #[error("BACKUP_AUTHENTICATION_FAILED")]
    Authentication,
    #[error("BACKUP_FORMAT_INVALID")]
    Format,
    #[error("BACKUP_IO_FAILED")]
    Io,
    #[error("BACKUP_TARGET_EXISTS")]
    Exists,
    #[error("BACKUP_KEYRING_UNAVAILABLE")]
    Keyring,
    #[error("BACKUP_CANCELLED")]
    Cancelled,
    #[error("BACKUP_CONFIRMATION_REQUIRED")]
    Confirmation,
}
/// Resultado del motor ciego; no confirma una importación propietaria de datos.
pub type Result<T> = std::result::Result<T, Error>;
#[derive(Clone)]
/// Mnemónico BIP-39 con memoria borrable y sin representación de depuración del secreto.
pub struct SovereignKey {
    mnemonic: Mnemonic,
}
impl std::fmt::Debug for SovereignKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("SovereignKey([REDACTED])")
    }
}
impl SovereignKey {
    /// Genera 12 o 24 palabras mediante entropía del sistema y checksum BIP-39.
    ///
    /// # Errors
    ///
    /// Falla si la longitud no está soportada o el sistema no puede proporcionar entropía.
    pub fn generate(words: u8) -> Result<Self> {
        let n = match words {
            12 => 16,
            24 => 32,
            _ => return Err(Error::Mnemonic),
        };
        let mut entropy = Zeroizing::new(vec![0; n]);
        getrandom::fill(&mut entropy).map_err(|_| Error::Mnemonic)?;
        Ok(Self {
            mnemonic: Mnemonic::from_entropy(&entropy).map_err(|_| Error::Mnemonic)?,
        })
    }
    /// Valida idioma inglés, checksum y longitud BIP-39 sin aceptar passphrases implícitas.
    ///
    /// # Errors
    ///
    /// Rechaza entradas que no satisfacen el formato y las restricciones del tipo.
    pub fn parse(phrase: &str) -> Result<Self> {
        let m = Mnemonic::parse_in(Language::English, phrase).map_err(|_| Error::Mnemonic)?;
        if !matches!(m.word_count(), 12 | 24) {
            return Err(Error::Mnemonic);
        }
        Ok(Self { mnemonic: m })
    }
    /// Solo el flujo de revelado/confirmación explícito obtiene el secreto.
    pub fn reveal(&self) -> Zeroizing<String> {
        Zeroizing::new(self.mnemonic.to_string())
    }
    /// Compara la confirmación con la frase de la llave sin exponerla en errores.
    pub fn matches(&self, phrase: &str) -> bool {
        use sha2::Digest;
        let a = Sha256::digest(self.reveal().as_bytes());
        let b = Sha256::digest(phrase.trim().as_bytes());
        use subtle::ConstantTimeEq;
        a.ct_eq(&b).into()
    }
    fn derive(&self, salt: &[u8]) -> Result<Zeroizing<[u8; 32]>> {
        let seed = Zeroizing::new(self.mnemonic.to_seed(""));
        let mut key = Zeroizing::new([0u8; 32]);
        Hkdf::<Sha256>::new(Some(salt), seed.as_slice())
            .expand(b"NB Digital .nbbackup v1", key.as_mut())
            .map_err(|_| Error::Format)?;
        Ok(key)
    }
    ///
    /// # Errors
    ///
    /// Falla si la cuenta no es válida o el llavero no puede conservar la custodia.
    pub fn store(&self, account: &str) -> Result<()> {
        keyring_entry(account)?
            .set_password(&self.reveal())
            .map_err(|_| Error::Keyring)
    }
    ///
    /// # Errors
    ///
    /// Falla si la evidencia no puede leerse, validarse o recuperarse del almacén propio.
    pub fn load(account: &str) -> Result<Self> {
        let phrase = Zeroizing::new(
            keyring_entry(account)?
                .get_password()
                .map_err(|_| Error::Keyring)?,
        );
        Self::parse(&phrase)
    }
    ///
    /// # Errors
    ///
    /// Falla si el llavero no permite retirar la custodia; una cuenta ya ausente no es un error.
    pub fn forget(account: &str) -> Result<()> {
        match keyring_entry(account)?.delete_credential() {
            Ok(()) | Err(keyring::v1::Error::NoEntry) => Ok(()),
            Err(_) => Err(Error::Keyring),
        }
    }
}
fn keyring_entry(account: &str) -> Result<keyring::Entry> {
    if account.len() != 64 || !account.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(Error::Keyring);
    }
    keyring::Entry::new("NB Backup Sovereign v1", account).map_err(|_| Error::Keyring)
}
pub use nb_protocol::infrastructure::{BackupManifest as Manifest, ExportKind};
fn validate_manifest(m: &Manifest) -> Result<()> {
    if m.schema != 1
        || m.export_version != 1
        || m.bytes > MAX_BYTES
        || !known_app(&m.app)
        || !hash(&m.sha256)
        || (m.kind == ExportKind::SqliteDelta) != m.base_sha256.is_some()
        || m.base_sha256.as_ref().is_some_and(|h| !hash(h))
    {
        return Err(Error::Format);
    }
    Ok(())
}
fn hash(s: &str) -> bool {
    s.len() == 64
        && s.bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}
fn known_app(s: &str) -> bool {
    matches!(
        s,
        "nb.hub"
            | "nb.sound"
            | "nb.books"
            | "nb.selfcare"
            | "nb.capital"
            | "nb.vault"
            | "nb.memory"
    )
}
fn read_source(path: &Path) -> Result<File> {
    let mut o = OpenOptions::new();
    o.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        o.custom_flags((rustix::fs::OFlags::NOFOLLOW | rustix::fs::OFlags::NONBLOCK).bits() as i32);
    }
    let f = o.open(path).map_err(|_| Error::Io)?;
    let m = f.metadata().map_err(|_| Error::Io)?;
    if !m.is_file() || m.len() > MAX_BYTES {
        return Err(Error::Format);
    }
    Ok(f)
}
fn new_output(path: &Path) -> Result<File> {
    let mut o = OpenOptions::new();
    o.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        o.mode(0o600);
    }
    o.open(path).map_err(|e| {
        if e.kind() == std::io::ErrorKind::AlreadyExists {
            Error::Exists
        } else {
            Error::Io
        }
    })
}
struct Staging<'a> {
    path: &'a Path,
    published: bool,
}
impl Drop for Staging<'_> {
    fn drop(&mut self) {
        if !self.published {
            let _ = std::fs::remove_file(self.path);
        }
    }
}
fn cipher(key: &SovereignKey, header: &[u8]) -> Result<XChaCha20Poly1305> {
    XChaCha20Poly1305::new_from_slice(key.derive(&header[8..24])?.as_slice())
        .map_err(|_| Error::Format)
}
fn crypt_nonce(header: &[u8], index: u64) -> [u8; 24] {
    let mut nonce = [0; 24];
    nonce[..16].copy_from_slice(&header[24..40]);
    nonce[16..].copy_from_slice(&index.to_be_bytes());
    nonce
}
fn write_chunk(
    out: &mut File,
    c: &XChaCha20Poly1305,
    h: &[u8],
    index: u64,
    plain: &[u8],
) -> Result<()> {
    let mut aad = h.to_vec();
    aad.extend_from_slice(&index.to_be_bytes());
    let encrypted = c
        .encrypt(
            XNonce::from_slice(&crypt_nonce(h, index)),
            Payload {
                msg: plain,
                aad: &aad,
            },
        )
        .map_err(|_| Error::Authentication)?;
    out.write_all(&(encrypted.len() as u32).to_be_bytes())
        .and_then(|_| out.write_all(&encrypted))
        .map_err(|_| Error::Io)
}
fn read_chunk(
    input: &mut File,
    c: &XChaCha20Poly1305,
    h: &[u8],
    index: u64,
    limit: usize,
) -> Result<Zeroizing<Vec<u8>>> {
    let mut size = [0; 4];
    input
        .read_exact(&mut size)
        .map_err(|_| Error::Authentication)?;
    let n = u32::from_be_bytes(size) as usize;
    if n < 16 || n > limit + 16 {
        return Err(Error::Format);
    }
    let mut encrypted = vec![0; n];
    input
        .read_exact(&mut encrypted)
        .map_err(|_| Error::Authentication)?;
    let mut aad = h.to_vec();
    aad.extend_from_slice(&index.to_be_bytes());
    c.decrypt(
        XNonce::from_slice(&crypt_nonce(h, index)),
        Payload {
            msg: &encrypted,
            aad: &aad,
        },
    )
    .map(Zeroizing::new)
    .map_err(|_| Error::Authentication)
}
/// El archivo de origen es una exportación elegida explícitamente, nunca una base privada descubierta.
///
/// # Errors
///
/// Rechaza frase, formato, autenticación, custodia o E/S inválidos; nunca confirma una salida incompleta.
pub fn create(
    key: &SovereignKey,
    source: &Path,
    destination: &Path,
    app: &str,
    kind: ExportKind,
    base: Option<String>,
) -> Result<Manifest> {
    create_cancellable(key, source, destination, app, kind, base, None)
}
///
/// # Errors
///
/// Rechaza origen/destino, llave o formato inválidos, E/S y cancelación; elimina la salida fallida.
pub fn create_cancellable(
    key: &SovereignKey,
    source: &Path,
    destination: &Path,
    app: &str,
    kind: ExportKind,
    base: Option<String>,
    cancel: Option<&std::sync::atomic::AtomicBool>,
) -> Result<Manifest> {
    if destination.extension().and_then(|s| s.to_str()) != Some("nbbackup") {
        return Err(Error::Format);
    }
    let mut input = read_source(source)?;
    let bytes = input.metadata().map_err(|_| Error::Io)?.len();
    // Reservar framing para que todo archivo creado quepa en el límite de lectura.
    if bytes > MAX_BYTES - (MAX_BYTES / BLOCK as u64 * 20 + 65536 + 128) {
        return Err(Error::Format);
    }
    let mut sha = Sha256::new();
    let mut buffer = Zeroizing::new(vec![0u8; BLOCK]);
    loop {
        check_cancel(cancel)?;
        let n = input.read(&mut buffer).map_err(|_| Error::Io)?;
        if n == 0 {
            break;
        }
        sha.update(&buffer[..n]);
    }
    let manifest = Manifest {
        schema: 1,
        app: app.into(),
        export_version: 1,
        kind,
        base_sha256: base,
        bytes,
        sha256: format!("{:x}", sha.finalize()),
    };
    validate_manifest(&manifest)?;
    use std::io::Seek;
    input.rewind().map_err(|_| Error::Io)?;
    let mut out = new_output(destination)?;
    let mut staging = Staging {
        path: destination,
        published: false,
    };
    let mut header = [0u8; 40];
    header[..8].copy_from_slice(MAGIC);
    getrandom::fill(&mut header[8..]).map_err(|_| Error::Io)?;
    out.write_all(&header).map_err(|_| Error::Io)?;
    let c = cipher(key, &header)?;
    write_chunk(
        &mut out,
        &c,
        &header,
        0,
        &serde_json::to_vec(&manifest).map_err(|_| Error::Format)?,
    )?;
    let mut count = 0u64;
    let mut index = 1;
    let mut second_hash = Sha256::new();
    while count < bytes {
        check_cancel(cancel)?;
        let n = ((bytes - count) as usize).min(BLOCK);
        input.read_exact(&mut buffer[..n]).map_err(|_| Error::Io)?;
        second_hash.update(&buffer[..n]);
        write_chunk(&mut out, &c, &header, index, &buffer[..n])?;
        count += n as u64;
        index += 1;
    }
    let mut extra = [0];
    if input.read(&mut extra).map_err(|_| Error::Io)? != 0
        || format!("{:x}", second_hash.finalize()) != manifest.sha256
    {
        return Err(Error::Io);
    }
    write_chunk(&mut out, &c, &header, index, b"END")?;
    out.sync_all().map_err(|_| Error::Io)?;
    staging.published = true;
    Ok(manifest)
}
/// Verifica todo antes de publicar el archivo restaurado. No ejecuta migraciones SQLite.
///
/// # Errors
///
/// Rechaza frase, formato, autenticación, custodia o E/S inválidos; nunca confirma una salida incompleta.
pub fn verify(key: &SovereignKey, source: &Path) -> Result<Manifest> {
    read_container(key, source, None, None)
}
///
/// # Errors
///
/// Rechaza frase, formato, autenticación, custodia o E/S inválidos; nunca confirma una salida incompleta.
pub fn restore(key: &SovereignKey, source: &Path, destination: &Path) -> Result<Manifest> {
    restore_cancellable(key, source, destination, None)
}
///
/// # Errors
///
/// Rechaza autenticación, truncado, destino existente, E/S o cancelación sin publicar una restauración incompleta.
pub fn restore_cancellable(
    key: &SovereignKey,
    source: &Path,
    destination: &Path,
    cancel: Option<&std::sync::atomic::AtomicBool>,
) -> Result<Manifest> {
    // Primera pasada íntegra: ninguna salida de contenido ante clave incorrecta/corrupción.
    let manifest = read_container(key, source, None, cancel)?;
    let mut out = new_output(destination)?;
    let mut staging = Staging {
        path: destination,
        published: false,
    };
    let actual = read_container(key, source, Some(&mut out), cancel)?;
    if actual != manifest {
        return Err(Error::Authentication);
    }
    out.sync_all().map_err(|_| Error::Io)?;
    staging.published = true;
    Ok(manifest)
}
fn read_container(
    key: &SovereignKey,
    source: &Path,
    mut output: Option<&mut File>,
    cancel: Option<&std::sync::atomic::AtomicBool>,
) -> Result<Manifest> {
    let mut f = read_source(source)?;
    let mut header = [0; 40];
    f.read_exact(&mut header).map_err(|_| Error::Format)?;
    if &header[..8] != MAGIC {
        return Err(Error::Format);
    }
    let c = cipher(key, &header)?;
    let m: Manifest = serde_json::from_slice(&read_chunk(&mut f, &c, &header, 0, 65536)?)
        .map_err(|_| Error::Format)?;
    validate_manifest(&m)?;
    let mut sha = Sha256::new();
    let mut count = 0;
    let mut index = 1;
    while count < m.bytes {
        check_cancel(cancel)?;
        let plain = read_chunk(&mut f, &c, &header, index, BLOCK)?;
        let expected = ((m.bytes - count) as usize).min(BLOCK);
        if plain.len() != expected {
            return Err(Error::Format);
        }
        sha.update(&plain);
        if let Some(out) = output.as_mut() {
            out.write_all(&plain).map_err(|_| Error::Io)?;
        }
        count += plain.len() as u64;
        index += 1;
    }
    if read_chunk(&mut f, &c, &header, index, 3)?.as_slice() != b"END"
        || format!("{:x}", sha.finalize()) != m.sha256
    {
        return Err(Error::Authentication);
    }
    let mut extra = [0];
    if f.read(&mut extra).map_err(|_| Error::Io)? != 0 {
        return Err(Error::Format);
    }
    Ok(m)
}

///
/// # Errors
///
/// Rechaza llave errónea, modificación, truncado, bytes extra, lectura fallida o cancelación.
pub fn verify_cancellable(
    key: &SovereignKey,
    source: &Path,
    cancel: Option<&std::sync::atomic::AtomicBool>,
) -> Result<Manifest> {
    read_container(key, source, None, cancel)
}
fn check_cancel(cancel: Option<&std::sync::atomic::AtomicBool>) -> Result<()> {
    if cancel.is_some_and(|v| v.load(std::sync::atomic::Ordering::Relaxed)) {
        Err(Error::Cancelled)
    } else {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn derivacion_estandar_determinista_y_cancelacion_sin_salida() {
        let key=SovereignKey::parse("abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about").unwrap();
        assert_eq!(
            key.derive(&[0u8; 16])
                .unwrap()
                .iter()
                .map(|b| format!("{b:02x}"))
                .collect::<String>(),
            "52875b236442b228b71fa19788f7aacc9573419dd766752df25acd6ac5ad8c19"
        );
        let temp = tempfile::tempdir().unwrap();
        let source = temp.path().join("source");
        let dest = temp.path().join("cancelled.nbbackup");
        std::fs::write(&source, b"cancelled export").unwrap();
        let cancelled = std::sync::atomic::AtomicBool::new(true);
        assert!(matches!(
            create_cancellable(
                &key,
                &source,
                &dest,
                "nb.hub",
                ExportKind::UserExport,
                None,
                Some(&cancelled)
            ),
            Err(Error::Cancelled)
        ));
        assert!(!dest.exists());
    }
    #[test]
    fn bip39_vectores_y_ciclo_cifrado_con_corrupcion() {
        let key=SovereignKey::parse("abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about").unwrap();
        assert!(SovereignKey::parse("abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon").is_err());
        let temp = tempfile::tempdir().unwrap();
        let original = temp.path().join("export.bin");
        let dest = temp.path().join("test.nbbackup");
        let restored = temp.path().join("restored.bin");
        let content = vec![42u8; BLOCK + 123];
        std::fs::write(&original, &content).unwrap();
        let manifest = create(
            &key,
            &original,
            &dest,
            "nb.hub",
            ExportKind::UserExport,
            None,
        )
        .unwrap();
        assert_eq!(verify(&key, &dest).unwrap(), manifest);
        restore(&key, &dest, &restored).unwrap();
        assert_eq!(std::fs::read(&restored).unwrap(), content);
        let wrong = SovereignKey::generate(24).unwrap();
        assert!(matches!(verify(&wrong, &dest), Err(Error::Authentication)));
        assert!(restore(&key, &dest, &restored).is_err());
        let mut bytes = std::fs::read(&dest).unwrap();
        bytes[100] ^= 1;
        std::fs::write(&dest, &bytes).unwrap();
        assert!(verify(&key, &dest).is_err());
        assert_eq!(format!("{key:?}"), "SovereignKey([REDACTED])");
    }
    #[test]
    fn doce_y_veinticuatro_palabras_y_rechazo_de_truncados() {
        for n in [12, 24] {
            let k = SovereignKey::generate(n).unwrap();
            assert!(k.matches(&k.reveal()));
            assert_eq!(k.reveal().split_whitespace().count(), n as usize);
        }
        let t = tempfile::tempdir().unwrap();
        let s = t.path().join("empty");
        std::fs::write(&s, []).unwrap();
        let p = t.path().join("empty.nbbackup");
        let k = SovereignKey::generate(12).unwrap();
        create(&k, &s, &p, "nb.hub", ExportKind::UserExport, None).unwrap();
        let bytes = std::fs::read(&p).unwrap();
        for end in [0, 8, 39, bytes.len() - 1] {
            std::fs::write(&p, &bytes[..end]).unwrap();
            assert!(verify(&k, &p).is_err());
        }
    }
}
