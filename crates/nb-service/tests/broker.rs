//! Ensayos aislados de nb-service; las respuestas de fixtures no se anuncian como capacidades reales.

#![cfg(any(unix, windows))]
#![allow(dead_code)]
#[path = "../../nb-capability/tests/support/mod.rs"]
mod owner_support;
mod support;
use nb_capability::port::Bootstrap;
use nb_protocol::{
    Operation, ResultData,
    capability::{ChangeResult, ResourceError},
    frame::write_frame,
    host::{AdminOperation, AdminOutcome, Permission},
};
use std::time::Duration;
use tokio::time::{sleep, timeout};

#[tokio::test]
async fn el_host_enruta_el_propietario_real_y_separa_permisos_por_recurso_y_operacion() {
    let fixture = owner_support::Fixture::new();
    let resource = fixture.resource();
    let initial = resource.read().unwrap();
    let session = nb_protocol::local::new_session().unwrap();
    let secret = nb_protocol::local::new_credential().unwrap();
    let (mut control, supervisor) = tokio::io::duplex(4096);
    write_frame(
        &mut control,
        &Bootstrap {
            session: session.clone(),
            credential: secret.clone(),
        },
    )
    .await
    .unwrap();
    let server = tokio::spawn(nb_capability::port::serve(resource.clone(), supervisor));
    let mut host = support::Host::start().await;
    timeout(Duration::from_secs(5), async {
        loop {
            if matches!(
                host.call(AdminOperation::RegisterOwner {
                    key: initial.key.clone(),
                    session: session.clone(),
                    credential: secret.clone(),
                    pid: std::process::id()
                })
                .await,
                AdminOutcome::Registered
            ) {
                break;
            }
            sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .unwrap();
    let (_, catalog_only) = host.grant(vec![Permission::ListCapabilities]).await;
    let mut hidden =
        nb_service::host::connect(&host.endpoint, catalog_only, host.child.id().unwrap())
            .await
            .unwrap();
    assert_eq!(
        hidden.call(Operation::ListCapabilities).await.unwrap(),
        ResultData::Capabilities {
            capabilities: vec![]
        }
    );
    assert!(
        hidden
            .call(Operation::ReadResource {
                key: initial.key.clone()
            })
            .await
            .is_err()
    );
    let (grant, credential) = host
        .grant(vec![
            Permission::ListCapabilities,
            Permission::ReadResource(initial.key.clone()),
            Permission::ChangeResource(initial.key.clone()),
            Permission::ObserveResource(initial.key.clone()),
        ])
        .await;
    let mut client =
        nb_service::host::connect(&host.endpoint, credential.clone(), host.child.id().unwrap())
            .await
            .unwrap();
    let ResultData::Capabilities { capabilities } =
        client.call(Operation::ListCapabilities).await.unwrap()
    else {
        panic!("catalogo esperado")
    };
    assert_eq!(capabilities.len(), 1);
    assert_eq!(capabilities[0].resource, initial.key);
    let ResultData::ResourceSnapshot(read) = client
        .call(Operation::ReadResource {
            key: initial.key.clone(),
        })
        .await
        .unwrap()
    else {
        panic!("lectura esperada")
    };
    assert_eq!(read.value, 0);
    let ResultData::ResourceChange(ChangeResult::Applied(changed)) = client
        .call(Operation::ChangeResource {
            key: initial.key.clone(),
            expected: read.revision.clone(),
            command: 7.into(),
        })
        .await
        .unwrap()
    else {
        panic!("commit esperado")
    };
    assert_eq!(fixture.stored(), (1, 7));
    assert!(matches!(
        client
            .call(Operation::ChangeResource {
                key: initial.key.clone(),
                expected: read.revision,
                command: 30.into()
            })
            .await
            .unwrap(),
        ResultData::ResourceChange(ChangeResult::Conflict(_))
    ));
    resource.compare_and_set(&changed.revision, 30).unwrap();
    assert!(
        matches!(client.call(Operation::ObserveResource{key:initial.key.clone(),after:changed.revision,wait_ms:100}).await.unwrap(),ResultData::ResourceSnapshot(s) if s.value == 30)
    );
    let mut other = initial.key.clone();
    other.installation_id =
        nb_protocol::capability::Identifier::try_from("otra-instalacion".to_owned()).unwrap();
    let mut denied =
        nb_service::host::connect(&host.endpoint, credential.clone(), host.child.id().unwrap())
            .await
            .unwrap();
    assert!(
        denied
            .call(Operation::ReadResource { key: other })
            .await
            .is_err()
    );
    host.call(AdminOperation::Revoke { grant_id: grant }).await;
    assert!(
        client
            .call(Operation::ReadResource {
                key: initial.key.clone()
            })
            .await
            .is_err()
    );
    assert!(
        nb_service::host::connect(&host.endpoint, credential, host.child.id().unwrap())
            .await
            .is_err()
    );
    let (_, read_only) = host
        .grant(vec![Permission::ReadResource(initial.key.clone())])
        .await;
    let mut read_only =
        nb_service::host::connect(&host.endpoint, read_only, host.child.id().unwrap())
            .await
            .unwrap();
    assert!(
        read_only
            .call(Operation::ChangeResource {
                key: initial.key.clone(),
                expected: resource.read().unwrap().revision.clone(),
                command: 1.into()
            })
            .await
            .is_err()
    );
    host.call(AdminOperation::UnregisterOwner {
        key: initial.key.clone(),
    })
    .await;
    let (_, new_reader) = host
        .grant(vec![Permission::ReadResource(initial.key.clone())])
        .await;
    let mut new_reader =
        nb_service::host::connect(&host.endpoint, new_reader, host.child.id().unwrap())
            .await
            .unwrap();
    assert!(matches!(
        new_reader
            .call(Operation::ReadResource {
                key: initial.key.clone()
            })
            .await
            .unwrap(),
        ResultData::ResourceFailure {
            code: ResourceError::Unavailable
        }
    ));
    host.stop().await;
    drop(control);
    server.await.unwrap().unwrap();
    assert_eq!(resource.read().unwrap().value, 30);
}
