//! Identidad del consumidor local de Hub. No es una clave editorial ni de NB Mesh.
mod directory;
use directory::Directory;
use nb_capability::attachment::{
    Access, AttachmentError, Challenge, ClientIdentity, Participants, Proof, PublicIdentity,
    SecretStore,
};
use nb_protocol::capability::{Epoch, ResourceKey};
use serde::{Deserialize, Serialize};
use std::{fmt, path::Path};
use zeroize::Zeroizing;

#[derive(Debug, thiserror::Error)]
/// Fallos de custodia, anclaje o prueba de identidad local.
pub enum Error {
    #[error("NO_CONSENT")]
    NoConsent,
    #[error("IDENTITY_STORAGE_FAILED")]
    Storage,
    #[error("IDENTITY_STATE_INVALID")]
    InvalidState,
    #[error("IDENTITY_STATE_UNSAFE")]
    UnsafeState,
    #[error("IDENTITY_BUSY")]
    Busy,
    #[error("IDENTITY_SECRET_STORE_UNAVAILABLE")]
    SecretStore,
    #[error(transparent)]
    Attachment(#[from] AttachmentError),
}
/// Resultado de identidad; un fallo del llavero no habilita custodia en texto plano.
pub type Result<T> = std::result::Result<T, Error>;
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Record {
    schema: u16,
    installation: Epoch,
    public: Option<PublicIdentity>,
}
struct NativeStore(keyring::v1::Entry);
impl NativeStore {
    fn open(installation: &Epoch) -> Result<Self> {
        let account = format!("local-attachment-v1.{}", String::from(installation.clone()));
        keyring::v1::Entry::new("NB Hub", &account)
            .map(Self)
            .map_err(|_| Error::SecretStore)
    }
}
impl SecretStore for NativeStore {
    fn load(&self) -> std::result::Result<Option<Zeroizing<Vec<u8>>>, AttachmentError> {
        match self.0.get_secret() {
            Ok(bytes) => Ok(Some(Zeroizing::new(bytes))),
            Err(keyring::v1::Error::NoEntry) => Ok(None),
            Err(_) => Err(AttachmentError::SecretStore),
        }
    }
    fn save(&self, secret: &[u8]) -> std::result::Result<(), AttachmentError> {
        self.0
            .set_secret(secret)
            .map_err(|_| AttachmentError::SecretStore)
    }
}
/// Identidad de adhesión local independiente de Mesh y de las claves editoriales.
pub struct Identity {
    installation: Epoch,
    client: ClientIdentity,
}
impl fmt::Debug for Identity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Identity(<redacted>)")
    }
}
impl Identity {
    /// Identificador público persistente de esta instalación, no una credencial.
    pub fn installation(&self) -> &Epoch {
        &self.installation
    }
    /// Extrae la identidad verificable sin copiar la clave privada.
    pub fn public(&self) -> PublicIdentity {
        self.client.public()
    }
    /// Firma el reto de adhesión dentro de la aplicación que custodia la identidad.
    ///
    /// # Errors
    ///
    /// Falla ante custodia inaccesible, anclaje diferente, prueba inválida o registro privado inseguro.
    pub fn prove(
        &self,
        challenge: &Challenge,
        resource: &ResourceKey,
        access: Access,
        participants: Participants,
    ) -> Result<Proof> {
        self.client
            .prove(challenge, resource, access, participants)
            .map_err(Error::from)
    }
}

/// No abre ni crea un llavero hasta una solicitud explícita de autorización.
///
/// # Errors
///
/// Falla ante custodia inaccesible, anclaje diferente, prueba inválida o registro privado inseguro.
pub fn load_or_create(root: &Path, consent: bool) -> Result<Identity> {
    if !consent {
        return Err(Error::NoConsent);
    }
    load_with(root, NativeStore::open)
}
fn record(directory: &Directory) -> Result<Option<Record>> {
    let record: Option<Record> = directory
        .read()?
        .map(|bytes| serde_json::from_slice(&bytes).map_err(|_| Error::InvalidState))
        .transpose()?;
    if record.as_ref().is_some_and(|record| record.schema != 1) {
        return Err(Error::InvalidState);
    }
    Ok(record)
}
fn store_record(directory: &Directory, record: &Record) -> Result<()> {
    directory.replace(&serde_json::to_vec(record).map_err(|_| Error::InvalidState)?)
}
fn load_with<S: SecretStore>(
    root: &Path,
    factory: impl FnOnce(&Epoch) -> Result<S>,
) -> Result<Identity> {
    let directory = Directory::open(root, true)?;
    let _lock = directory.lock()?;
    let mut record = match record(&directory)? {
        Some(record) => record,
        None => {
            let pending = Record {
                schema: 1,
                installation: nb_protocol::local::new_session().map_err(|_| Error::Storage)?,
                public: None,
            };
            store_record(&directory, &pending)?;
            pending
        }
    };
    let store = factory(&record.installation)?;
    let identity = ClientIdentity::open(&store, record.public.is_none())?;
    let public = identity.public();
    if let Some(expected) = &record.public {
        if expected != &public {
            return Err(Error::InvalidState);
        }
    } else {
        record.public = Some(public);
        store_record(&directory, &record)?;
    }
    Ok(Identity {
        installation: record.installation,
        client: identity,
    })
}

/// Solo metadatos locales: no desbloquea un llavero ni confirma permisos de Sound.
///
/// # Errors
///
/// Falla ante custodia inaccesible, anclaje diferente, prueba inválida o registro privado inseguro.
pub fn public_identity(root: &Path) -> Result<Option<PublicIdentity>> {
    if !root.try_exists().map_err(|_| Error::Storage)? {
        return Ok(None);
    }
    let directory = Directory::open(root, false)?;
    let _lock = directory.lock()?;
    Ok(record(&directory)?.and_then(|record| record.public))
}

#[cfg(test)]
mod tests;
