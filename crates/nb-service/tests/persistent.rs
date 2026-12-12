//! Ensayos aislados de nb-service; las respuestas de fixtures no se anuncian como capacidades reales.

#![cfg(any(unix, windows))]
mod support;
use nb_protocol::{
    ErrorCode, Operation, ResultData,
    client::ClientError,
    frame::{read_frame, write_frame},
    host::{AdminOperation, AdminOutcome, AdminRequest, AdminResponse, Permission},
};
use nb_service::host::connect;
use std::time::Duration;
use support::Host;
use tokio::{io::AsyncWriteExt, time::timeout};

#[tokio::test]
async fn el_pid_esperado_proviene_del_supervisor_y_no_se_acepta_otro_servidor() {
    timeout(Duration::from_secs(10), async {
        let mut host = Host::start().await;
        let (_, credential) = host.grant(vec![Permission::Ping]).await;
        assert!(
            connect(&host.endpoint, credential.clone(), std::process::id())
                .await
                .is_err()
        );
        let mut client = connect(&host.endpoint, credential, host.child.id().unwrap())
            .await
            .unwrap();
        assert_eq!(
            client.call(Operation::Ping).await.unwrap(),
            ResultData::Pong
        );
        drop(client);
        host.stop().await;
    })
    .await
    .unwrap();
}

#[tokio::test]
async fn cerrar_clientes_no_cierra_el_host_y_las_sesiones_son_independientes() {
    timeout(Duration::from_secs(10), async {
        let mut host = Host::start().await;
        let (_, credential) = host.grant(vec![Permission::Ping]).await;
        let mut first = connect(&host.endpoint, credential.clone(), host.child.id().unwrap())
            .await
            .unwrap();
        let mut second = connect(&host.endpoint, credential.clone(), host.child.id().unwrap())
            .await
            .unwrap();
        assert_eq!(
            first.call(Operation::Shutdown).await.unwrap(),
            ResultData::ShuttingDown
        );
        drop(first);
        assert_eq!(
            second.call(Operation::Ping).await.unwrap(),
            ResultData::Pong
        );
        drop(second);
        let mut third = connect(&host.endpoint, credential, host.child.id().unwrap())
            .await
            .unwrap();
        assert_eq!(third.call(Operation::Ping).await.unwrap(), ResultData::Pong);
        drop(third);
        host.stop().await;
    })
    .await
    .unwrap();
}

#[tokio::test]
async fn un_permiso_ausente_se_rechaza_sin_afectar_otros_clientes() {
    timeout(Duration::from_secs(10), async {
        let mut host = Host::start().await;
        let (_, credential) = host.grant(vec![Permission::Ping]).await;
        let mut denied = connect(&host.endpoint, credential.clone(), host.child.id().unwrap())
            .await
            .unwrap();
        let mut allowed = connect(&host.endpoint, credential, host.child.id().unwrap())
            .await
            .unwrap();
        assert!(matches!(
            denied.call(Operation::ListCapabilities).await,
            Err(ClientError::Remote(ErrorCode::PermissionDenied))
        ));
        assert_eq!(
            allowed.call(Operation::Ping).await.unwrap(),
            ResultData::Pong
        );
        drop((denied, allowed));
        host.stop().await;
    })
    .await
    .unwrap();
}

#[tokio::test]
async fn revocar_invalida_conexiones_existentes_y_reconexion() {
    timeout(Duration::from_secs(10), async {
        let mut host = Host::start().await;
        let (id, credential) = host.grant(vec![Permission::Ping]).await;
        let mut client = connect(&host.endpoint, credential.clone(), host.child.id().unwrap())
            .await
            .unwrap();
        assert!(matches!(
            host.call(AdminOperation::Revoke { grant_id: id }).await,
            AdminOutcome::Revoked
        ));
        assert!(matches!(
            client.call(Operation::Ping).await,
            Err(ClientError::Remote(ErrorCode::Unauthorized))
        ));
        assert!(
            connect(&host.endpoint, credential, host.child.id().unwrap())
                .await
                .is_err()
        );
        drop(client);
        host.stop().await;
    })
    .await
    .unwrap();
}

#[tokio::test]
async fn renovar_por_canal_privado_conserva_permisos_y_revocacion() {
    timeout(Duration::from_secs(10), async {
        let mut host = Host::start().await;
        let (id, credential) = host.grant(vec![Permission::Ping]).await;
        let mut client = connect(&host.endpoint, credential.clone(), host.child.id().unwrap())
            .await
            .unwrap();
        assert!(matches!(
            host.call(AdminOperation::Renew { grant_id: id }).await,
            AdminOutcome::Renewed {
                expires_in_seconds: 900
            }
        ));
        assert_eq!(
            client.call(Operation::Ping).await.unwrap(),
            ResultData::Pong
        );
        assert!(matches!(
            client.call(Operation::ListCapabilities).await,
            Err(ClientError::Remote(ErrorCode::PermissionDenied))
        ));
        let mut reconnected = connect(&host.endpoint, credential.clone(), host.child.id().unwrap())
            .await
            .unwrap();
        assert!(matches!(
            host.call(AdminOperation::Revoke { grant_id: id }).await,
            AdminOutcome::Revoked
        ));
        assert!(matches!(
            host.call(AdminOperation::Renew { grant_id: id }).await,
            AdminOutcome::Error {
                code: nb_protocol::host::AdminError::GrantNotFound
            }
        ));
        assert!(matches!(
            reconnected.call(Operation::Ping).await,
            Err(ClientError::Remote(ErrorCode::Unauthorized))
        ));
        assert!(
            connect(&host.endpoint, credential, host.child.id().unwrap())
                .await
                .is_err()
        );
        drop((client, reconnected));
        host.stop().await;
    })
    .await
    .unwrap();
}

#[tokio::test]
async fn eof_del_supervisor_termina_el_host_aunque_queden_clientes_abiertos() {
    timeout(Duration::from_secs(10), async {
        let mut host = Host::start().await;
        let (_, credential) = host.grant(vec![Permission::Ping]).await;
        let mut client = connect(&host.endpoint, credential, host.child.id().unwrap())
            .await
            .unwrap();
        drop(host.writer.take());
        assert!(host.child.wait().await.unwrap().success());
        assert!(client.call(Operation::Ping).await.is_err());
        assert!(nb_service::host::endpoint_is_closed(&host.endpoint).unwrap());
        #[cfg(unix)]
        assert!(!host.endpoint.parent().unwrap().exists());
    })
    .await
    .unwrap();
}

#[tokio::test]
async fn aceptar_clientes_no_cancela_un_frame_parcial_del_supervisor() {
    timeout(Duration::from_secs(10), async {
        let mut host = Host::start().await;
        let (_, credential) = host.grant(vec![Permission::Ping]).await;
        let id = host.next_id;
        host.next_id += 1;
        let mut frame = Vec::new();
        write_frame(
            &mut frame,
            &AdminRequest {
                id,
                operation: AdminOperation::Grant {
                    principal: "nb.test.second".into(),
                    permissions: vec![Permission::Ping],
                },
            },
        )
        .await
        .unwrap();
        host.writer
            .as_mut()
            .unwrap()
            .write_all(&frame[..2])
            .await
            .unwrap();
        let mut client = connect(&host.endpoint, credential, host.child.id().unwrap())
            .await
            .unwrap();
        assert_eq!(
            client.call(Operation::Ping).await.unwrap(),
            ResultData::Pong
        );
        host.writer
            .as_mut()
            .unwrap()
            .write_all(&frame[2..])
            .await
            .unwrap();
        let response: AdminResponse = read_frame(&mut host.reader).await.unwrap().unwrap();
        assert_eq!(response.id, id);
        assert!(matches!(response.outcome, AdminOutcome::Granted { .. }));
        drop(client);
        host.stop().await;
    })
    .await
    .unwrap();
}
