//! Ensayos aislados de nb-service; las respuestas de fixtures no se anuncian como capacidades reales.

#![cfg(unix)]
mod support;
use nb_protocol::{
    Operation, PROTOCOL_VERSION, Request, Response, ResultData,
    frame::{read_frame, write_frame},
    host::{AdminOperation, AdminOutcome, Credential, Permission},
};
use nb_service::host::{connect, validate_endpoint};
use std::{
    fs,
    os::unix::fs::{MetadataExt, PermissionsExt},
    time::Duration,
};
use support::Host;
use tokio::{io::AsyncWriteExt, net::UnixStream, time::timeout};

#[tokio::test]
async fn credencial_desconocida_y_protocolo_sin_autenticar_no_derriban_el_host() {
    timeout(Duration::from_secs(10), async {
        let mut host = Host::start().await;
        let credential = Credential::from_secret("0".repeat(64)).unwrap();
        assert!(
            connect(&host.endpoint, credential, host.child.id().unwrap())
                .await
                .is_err()
        );
        let mut malformed = UnixStream::connect(&host.endpoint).await.unwrap();
        malformed.write_all(&u32::MAX.to_be_bytes()).await.unwrap();
        drop(malformed);
        let mut anonymous = UnixStream::connect(&host.endpoint).await.unwrap();
        write_frame(
            &mut anonymous,
            &Request {
                id: 1,
                operation: Operation::Hello {
                    protocol_version: PROTOCOL_VERSION,
                },
            },
        )
        .await
        .unwrap();
        assert!(
            read_frame::<_, Response>(&mut anonymous)
                .await
                .unwrap()
                .is_none()
        );
        drop(anonymous);
        let (_, credential) = host.grant(vec![Permission::Ping]).await;
        let mut valid = connect(&host.endpoint, credential, host.child.id().unwrap())
            .await
            .unwrap();
        assert_eq!(valid.call(Operation::Ping).await.unwrap(), ResultData::Pong);
        drop(valid);
        host.stop().await;
    })
    .await
    .unwrap();
}

#[tokio::test]
async fn permisos_de_directorio_y_socket_se_crean_y_validan() {
    timeout(Duration::from_secs(10), async {
        let host = Host::start().await;
        assert_eq!(
            fs::metadata(host.endpoint.parent().unwrap())
                .unwrap()
                .mode()
                & 0o777,
            0o700
        );
        assert_eq!(fs::metadata(&host.endpoint).unwrap().mode() & 0o777, 0o600);
        validate_endpoint(&host.endpoint).unwrap();
        fs::set_permissions(
            host.endpoint.parent().unwrap(),
            fs::Permissions::from_mode(0o755),
        )
        .unwrap();
        assert!(validate_endpoint(&host.endpoint).is_err());
        fs::set_permissions(
            host.endpoint.parent().unwrap(),
            fs::Permissions::from_mode(0o700),
        )
        .unwrap();
        fs::set_permissions(&host.endpoint, fs::Permissions::from_mode(0o666)).unwrap();
        assert!(validate_endpoint(&host.endpoint).is_err());
        fs::set_permissions(&host.endpoint, fs::Permissions::from_mode(0o600)).unwrap();
        host.stop().await;
    })
    .await
    .unwrap();
}

#[tokio::test]
async fn una_ruta_simbolica_no_se_acepta_como_socket() {
    timeout(Duration::from_secs(10), async {
        let host = Host::start().await;
        let link = host.endpoint.with_file_name("link.sock");
        std::os::unix::fs::symlink(&host.endpoint, &link).unwrap();
        assert!(validate_endpoint(&link).is_err());
        fs::remove_file(link).unwrap();
        host.stop().await;
    })
    .await
    .unwrap();
}

#[tokio::test]
async fn el_host_no_elimina_recursivamente_archivos_inesperados() {
    timeout(Duration::from_secs(10), async {
        let mut host = Host::start().await;
        let extra = host.endpoint.with_file_name("conservar.txt");
        fs::write(&extra, "contenido de prueba").unwrap();
        assert!(matches!(
            host.call(AdminOperation::Shutdown).await,
            AdminOutcome::ShuttingDown
        ));
        drop(host.writer.take());
        assert!(host.child.wait().await.unwrap().success());
        assert!(!host.endpoint.exists());
        assert!(extra.exists());
        fs::remove_file(extra).unwrap();
        fs::remove_dir(host.endpoint.parent().unwrap()).unwrap();
    })
    .await
    .unwrap();
}
