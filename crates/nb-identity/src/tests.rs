//! Ensayos aislados de nb-identity; las respuestas de fixtures no se anuncian como capacidades reales.

use super::*;
use std::{cell::RefCell, collections::BTreeMap, rc::Rc};

#[derive(Clone, Default)]
struct Storage(Rc<RefCell<BTreeMap<String, Vec<u8>>>>);
struct Entry {
    storage: Storage,
    account: String,
    unavailable: bool,
}
impl SecretStore for Entry {
    fn load(&self) -> std::result::Result<Option<Zeroizing<Vec<u8>>>, AttachmentError> {
        if self.unavailable {
            return Err(AttachmentError::SecretStore);
        }
        Ok(self
            .storage
            .0
            .borrow()
            .get(&self.account)
            .cloned()
            .map(Zeroizing::new))
    }
    fn save(&self, bytes: &[u8]) -> std::result::Result<(), AttachmentError> {
        if self.unavailable {
            return Err(AttachmentError::SecretStore);
        }
        self.storage
            .0
            .borrow_mut()
            .insert(self.account.clone(), bytes.to_vec());
        Ok(())
    }
}
impl Storage {
    fn entry(&self, id: &Epoch) -> Result<Entry> {
        Ok(Entry {
            storage: self.clone(),
            account: id.clone().into(),
            unavailable: false,
        })
    }
}
fn temp() -> tempfile::TempDir {
    let temp = tempfile::tempdir().unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(temp.path(), std::fs::Permissions::from_mode(0o700)).unwrap();
    }
    temp
}
#[test]
fn el_consentimiento_se_comprueba_antes_de_crear_archivos_o_abrir_el_llavero() {
    let temp = temp();
    let root = temp.path().join("identity");
    assert!(matches!(
        load_or_create(&root, false),
        Err(Error::NoConsent)
    ));
    assert!(!root.exists());
    assert!(public_identity(&root).unwrap().is_none());
    assert!(!root.exists());
}
#[test]
fn una_identidad_confirmada_sobrevive_al_reinicio_y_su_clave_no_esta_en_el_archivo() {
    let temp = temp();
    let storage = Storage::default();
    let first = load_with(temp.path(), |id| storage.entry(id)).unwrap();
    let public = first.public();
    let installation = first.installation().clone();
    drop(first);
    let second = load_with(temp.path(), |id| storage.entry(id)).unwrap();
    assert_eq!(second.public(), public);
    assert_eq!(second.installation(), &installation);
    assert_eq!(public_identity(temp.path()).unwrap(), Some(public));
    let bytes = std::fs::read(temp.path().join("identity.json")).unwrap();
    let secret = storage.0.borrow().values().next().unwrap().clone();
    assert!(!bytes.windows(32).any(|part| part == secret));
    assert_eq!(format!("{second:?}"), "Identity(<redacted>)");
}
#[test]
fn una_clave_perdida_o_cambiada_no_se_reemplaza_desde_el_archivo_publico() {
    let temp = temp();
    let storage = Storage::default();
    let first = load_with(temp.path(), |id| storage.entry(id)).unwrap();
    let before = std::fs::read(temp.path().join("identity.json")).unwrap();
    storage.0.borrow_mut().clear();
    assert!(matches!(
        load_with(temp.path(), |id| storage.entry(id)),
        Err(Error::Attachment(AttachmentError::IdentityMissing))
    ));
    assert!(storage.0.borrow().is_empty());
    assert_eq!(
        std::fs::read(temp.path().join("identity.json")).unwrap(),
        before
    );
    storage
        .0
        .borrow_mut()
        .insert(first.installation().clone().into(), vec![7; 32]);
    assert!(matches!(
        load_with(temp.path(), |id| storage.entry(id)),
        Err(Error::InvalidState)
    ));
}
#[test]
fn la_referencia_pendiente_se_recupera_sin_rotar_la_clave_tras_una_caida() {
    let temp = temp();
    let storage = Storage::default();
    let first = load_with(temp.path(), |id| storage.entry(id)).unwrap();
    let directory = Directory::open(temp.path(), false).unwrap();
    let mut record = record(&directory).unwrap().unwrap();
    record.public = None;
    store_record(&directory, &record).unwrap();
    let recovered = load_with(temp.path(), |id| storage.entry(id)).unwrap();
    assert_eq!(first.public(), recovered.public());
    assert_eq!(storage.0.borrow().len(), 1);
}
#[test]
fn un_llavero_ausente_conserva_la_referencia_y_nunca_escribe_una_clave_local() {
    let temp = temp();
    let storage = Storage::default();
    assert!(
        load_with(temp.path(), |id| {
            let mut entry = storage.entry(id)?;
            entry.unavailable = true;
            Ok(entry)
        })
        .is_err()
    );
    assert!(storage.0.borrow().is_empty());
    let record = record(&Directory::open(temp.path(), false).unwrap())
        .unwrap()
        .unwrap();
    assert!(record.public.is_none());
    assert!(public_identity(temp.path()).unwrap().is_none());
    assert!(load_with(temp.path(), |id| storage.entry(id)).is_ok());
}
#[test]
fn los_estados_danados_y_las_operaciones_concurrentes_se_rechazan() {
    let temp = temp();
    let storage = Storage::default();
    let directory = Directory::open(temp.path(), false).unwrap();
    let lock = directory.lock().unwrap();
    assert!(matches!(
        load_with(temp.path(), |id| storage.entry(id)),
        Err(Error::Busy)
    ));
    drop(lock);
    directory.replace(b"null").unwrap();
    assert!(matches!(
        load_with(temp.path(), |id| storage.entry(id)),
        Err(Error::InvalidState)
    ));
    assert!(storage.0.borrow().is_empty());
}
#[cfg(unix)]
#[test]
fn los_enlaces_no_redirigen_la_identidad_local() {
    let temp = temp();
    let root = temp.path().join("identity");
    let other = temp.path().join("other");
    std::fs::create_dir(&other).unwrap();
    std::os::unix::fs::symlink(&other, &root).unwrap();
    let storage = Storage::default();
    assert!(load_with(&root, |id| storage.entry(id)).is_err());
    assert!(storage.0.borrow().is_empty());
}

/// Opt-in: usa una cuenta aleatoria del llavero real y elimina solo esa entrada.
/// No se ejecuta en la suite portable ni se sustituye por el almacén en memoria.
#[test]
#[ignore = "requiere una sesión con llavero nativo disponible"]
fn llavero_nativo_conserva_identidad_y_rechaza_clave_eliminada() {
    struct Cleanup(NativeStore);
    impl Drop for Cleanup {
        fn drop(&mut self) {
            // También protege una aserción fallida después de crear la entrada.
            let _ = self.0.0.delete_credential();
        }
    }
    let temp = temp();
    let directory = Directory::open(temp.path(), true).unwrap();
    let pending = Record {
        schema: 1,
        installation: nb_protocol::local::new_session().unwrap(),
        public: None,
    };
    store_record(&directory, &pending).unwrap();
    let cleanup = Cleanup(NativeStore::open(&pending.installation).expect("llavero no disponible"));
    assert!(cleanup.0.load().expect("lectura nativa fallida").is_none());
    let first = load_or_create(temp.path(), true).expect("creación nativa fallida");
    let public = first.public();
    drop(first);
    let reopened = load_or_create(temp.path(), true).expect("reapertura nativa fallida");
    assert_eq!(public, reopened.public());
    assert_eq!(public_identity(temp.path()).unwrap(), Some(public));
    drop(reopened);
    cleanup
        .0
        .0
        .delete_credential()
        .expect("limpieza nativa fallida");
    assert!(cleanup.0.load().unwrap().is_none());
    assert!(matches!(
        load_or_create(temp.path(), true),
        Err(Error::Attachment(AttachmentError::IdentityMissing))
    ));
    assert!(cleanup.0.load().unwrap().is_none());
}
