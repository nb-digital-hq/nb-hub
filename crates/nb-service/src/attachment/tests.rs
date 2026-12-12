//! Ensayos aislados de nb-service; las respuestas de fixtures no se anuncian como capacidades reales.

use super::*;
fn spec() -> AttachmentSpec {
    AttachmentSpec {
        key: ResourceKey {
            app_id: "nb.sound".to_owned().try_into().unwrap(),
            installation_id: "fixture".to_owned().try_into().unwrap(),
            capability_id: "backup.frequency".to_owned().try_into().unwrap(),
            major_version: std::num::NonZeroU16::MIN,
            resource_id: "schedule".to_owned().try_into().unwrap(),
        },
        invitation: local::new_session().unwrap(),
        pid: std::num::NonZeroU32::new(std::process::id()).unwrap(),
        executable: PrivatePath::new(std::env::current_exe().unwrap()),
    }
}
#[tokio::test]
async fn configurar_y_rechazar_sin_consentimiento_no_crean_identidad_ni_abren_llavero() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().join("identity");
    let mut manager = Manager::new(Broker::default());
    manager.configure(PrivatePath::new(root.clone())).unwrap();
    manager.configure(PrivatePath::new(root.clone())).unwrap();
    assert_eq!(
        manager.configure(PrivatePath::new(temp.path().join("other"))),
        Err(AdminError::OwnerMismatch)
    );
    assert_eq!(
        manager.begin(spec(), false).await,
        Err(AdminError::InvalidPermissions)
    );
    let mut invalid = spec();
    invalid.key.app_id = "nb.other".to_owned().try_into().unwrap();
    assert_eq!(
        manager.begin(invalid, true).await,
        Err(AdminError::OwnerMismatch)
    );
    assert!(!root.exists());
    assert_eq!(
        manager.report(&local::new_session().unwrap()).err(),
        Some(AdminError::AttachmentNotFound)
    );
}

#[tokio::test]
async fn cancelar_y_volver_a_empezar_no_reutiliza_un_join_handle_consumido() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().join("identity");
    let mut manager = Manager::new(Broker::default());
    manager.configure(PrivatePath::new(root.clone())).unwrap();
    // Runtime de un hilo: cancelar ocurre antes de ceder la ejecución al worker.
    for _ in 0..2 {
        let id = manager.begin(spec(), true).await.unwrap();
        assert!(matches!(
            manager.report(&id).unwrap().result,
            AttachmentState::Pending
        ));
        assert_eq!(
            manager.begin(spec(), true).await,
            Err(AdminError::OwnerLimit)
        );
        manager.cancel(&id).await.unwrap();
        manager.cancel(&id).await.unwrap();
        assert!(matches!(
            manager.report(&id).unwrap().result,
            AttachmentState::Cancelled
        ));
    }
    assert!(!root.exists());
}

#[cfg(target_os = "linux")]
#[tokio::test]
async fn otro_pid_falla_antes_de_tocar_la_identidad_y_no_bloquea_consultar_el_trabajo() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().join("identity");
    let mut manager = Manager::new(Broker::default());
    manager.configure(PrivatePath::new(root.clone())).unwrap();
    for _ in 0..2 {
        let mut other = spec();
        other.pid = std::num::NonZeroU32::MAX;
        let id = manager.begin(other, true).await.unwrap();
        tokio::time::timeout(std::time::Duration::from_secs(2), async {
            loop {
                match manager.report(&id).unwrap().result {
                    AttachmentState::Failed {
                        code: AttachmentFailure::OwnerMismatch,
                    } => break,
                    AttachmentState::Pending => {
                        tokio::time::sleep(std::time::Duration::from_millis(1)).await
                    }
                    _ => panic!("estado inesperado"),
                }
            }
        })
        .await
        .unwrap();
        assert!(!root.exists());
    }
}

#[test]
fn nb_books_también_es_una_capacidad_admitida_y_independiente() {
    let mut books = spec();
    books.key.app_id = "nb.books".to_owned().try_into().unwrap();
    assert!(supported_attachment_key(&books.key));
}

#[test]
fn nb_selfcare_es_una_capacidad_admitida_y_lo_ajeno_no() {
    let mut selfcare = spec();
    selfcare.key.app_id = "nb.selfcare".to_owned().try_into().unwrap();
    assert!(supported_attachment_key(&selfcare.key));
    let mut ajena = spec();
    ajena.key.app_id = "nb.capital".to_owned().try_into().unwrap();
    assert!(!supported_attachment_key(&ajena.key));
}

#[cfg(target_os = "linux")]
#[test]
fn un_tid_del_mismo_ejecutable_no_se_confunde_con_un_pid_propietario() {
    std::thread::spawn(|| {
        let thread = std::fs::read_link("/proc/thread-self").unwrap();
        let tid: u32 = thread
            .file_name()
            .unwrap()
            .to_str()
            .unwrap()
            .parse()
            .unwrap();
        assert_ne!(tid, std::process::id());
        let mut thread_spec = spec();
        assert!(owner_matches(&thread_spec));
        thread_spec.pid = std::num::NonZeroU32::new(tid).unwrap();
        assert!(!owner_matches(&thread_spec));
    })
    .join()
    .unwrap();
}
