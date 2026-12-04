//! Ensayos aislados de nb-service; las respuestas de fixtures no se anuncian como capacidades reales.

use std::{process::Stdio, time::Duration};

use nb_protocol::{
    ErrorCode, Operation, Outcome, PROTOCOL_VERSION, Request, Response, ResultData,
    client::Client,
    frame::{read_frame, write_frame},
};
use tokio::{
    io::AsyncWriteExt,
    process::{Child, Command},
    time::timeout,
};

fn service() -> Child {
    Command::new(env!("CARGO_BIN_EXE_nb-service"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true)
        .spawn()
        .unwrap()
}

#[tokio::test]
async fn dos_procesos_negocian_consultan_y_cierran_sin_proveedores_ficticios() {
    timeout(Duration::from_secs(10), async {
        let mut child = service();
        let mut client = Client::connect(child.stdout.take().unwrap(), child.stdin.take().unwrap())
            .await
            .unwrap();
        assert_eq!(
            client.call(Operation::Ping).await.unwrap(),
            ResultData::Pong
        );
        assert_eq!(
            client.call(Operation::ListCapabilities).await.unwrap(),
            ResultData::Capabilities {
                capabilities: vec![]
            }
        );
        assert_eq!(
            client.call(Operation::Shutdown).await.unwrap(),
            ResultData::ShuttingDown
        );
        assert!(client.call(Operation::Ping).await.is_err());
        drop(client);
        assert!(child.wait().await.unwrap().success());
    })
    .await
    .unwrap();
}

#[tokio::test]
async fn incompatibilidad_se_responde_y_el_proceso_termina() {
    timeout(Duration::from_secs(10), async {
        let mut child = service();
        let mut input = child.stdin.take().unwrap();
        let mut output = child.stdout.take().unwrap();
        write_frame(
            &mut input,
            &Request {
                id: 1,
                operation: Operation::Hello {
                    protocol_version: PROTOCOL_VERSION + 1,
                },
            },
        )
        .await
        .unwrap();
        let response: Response = read_frame(&mut output).await.unwrap().unwrap();
        assert_eq!(
            response.outcome,
            Outcome::Error(ErrorCode::IncompatibleVersion)
        );
        assert!(
            read_frame::<_, Response>(&mut output)
                .await
                .unwrap()
                .is_none()
        );
        assert!(child.wait().await.unwrap().success());
    })
    .await
    .unwrap();
}

#[tokio::test]
async fn cerrar_el_canal_del_padre_no_deja_el_servicio_huerfano() {
    timeout(Duration::from_secs(10), async {
        let mut child = service();
        drop(child.stdin.take());
        assert!(child.wait().await.unwrap().success());
    })
    .await
    .unwrap();
}

#[tokio::test]
async fn cabecera_maliciosa_cierra_sin_escribir_datos_en_stdout() {
    timeout(Duration::from_secs(10), async {
        let mut child = service();
        child
            .stdin
            .as_mut()
            .unwrap()
            .write_all(&u32::MAX.to_be_bytes())
            .await
            .unwrap();
        let result = child.wait_with_output().await.unwrap();
        assert!(!result.status.success());
        assert!(result.stdout.is_empty());
        assert_eq!(
            String::from_utf8(result.stderr).unwrap().trim(),
            "INVALID_FRAME_LENGTH"
        );
    })
    .await
    .unwrap();
}

#[tokio::test]
async fn una_negociacion_silenciosa_vence_aunque_stdin_siga_abierto() {
    timeout(Duration::from_secs(10), async {
        let mut child = service();
        // Conservar el escritor abierto comprueba que el timeout no depende del EOF.
        let input = child.stdin.take().unwrap();
        assert!(!child.wait().await.unwrap().success());
        drop(input);
    })
    .await
    .unwrap();
}
