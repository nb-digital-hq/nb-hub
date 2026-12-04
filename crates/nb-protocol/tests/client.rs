//! Ensayos aislados de nb-protocol; las respuestas de fixtures no se anuncian como capacidades reales.

use std::time::Duration;

use nb_protocol::{
    Operation, Outcome, PROTOCOL_VERSION, Request, Response, ResultData,
    client::{Client, ClientError},
    frame::{read_frame, write_frame},
};
use tokio::{
    io::{AsyncRead, AsyncWrite, duplex, split},
    time::timeout,
};

async fn handshake<S: AsyncRead + AsyncWrite + Unpin>(server: &mut S) {
    let request: Request = read_frame(server).await.unwrap().unwrap();
    write_frame(
        server,
        &Response {
            id: request.id,
            outcome: Outcome::Ok(ResultData::Hello {
                protocol_version: PROTOCOL_VERSION,
            }),
        },
    )
    .await
    .unwrap();
}

#[tokio::test]
async fn una_respuesta_con_id_distinto_invalida_el_cliente() {
    let (stream, mut server) = duplex(1024);
    let (reader, writer) = split(stream);
    let peer = async {
        handshake(&mut server).await;
        let request: Request = read_frame(&mut server).await.unwrap().unwrap();
        write_frame(
            &mut server,
            &Response {
                id: request.id + 1,
                outcome: Outcome::Ok(ResultData::Pong),
            },
        )
        .await
        .unwrap();
    };
    let caller = async {
        let mut client = Client::connect(reader, writer).await.unwrap();
        assert!(matches!(
            client.call(Operation::Ping).await,
            Err(ClientError::ResponseId)
        ));
        assert!(matches!(
            client.call(Operation::Ping).await,
            Err(ClientError::Closed)
        ));
    };
    tokio::join!(peer, caller);
}

#[tokio::test]
async fn una_respuesta_con_tipo_equivocado_no_se_confunde_con_exito() {
    let (stream, mut server) = duplex(1024);
    let (reader, writer) = split(stream);
    let peer = async {
        handshake(&mut server).await;
        let request: Request = read_frame(&mut server).await.unwrap().unwrap();
        write_frame(
            &mut server,
            &Response {
                id: request.id,
                outcome: Outcome::Ok(ResultData::ShuttingDown),
            },
        )
        .await
        .unwrap();
    };
    let caller = async {
        let mut client = Client::connect(reader, writer).await.unwrap();
        assert!(matches!(
            client.call(Operation::Ping).await,
            Err(ClientError::UnexpectedResponse)
        ));
        assert!(matches!(
            client.call(Operation::Ping).await,
            Err(ClientError::Closed)
        ));
    };
    tokio::join!(peer, caller);
}

#[tokio::test]
async fn cancelar_una_solicitud_impide_consumir_su_respuesta_como_si_fuera_otra() {
    let (stream, mut server) = duplex(1024);
    let (reader, writer) = split(stream);
    let peer = async {
        handshake(&mut server).await;
        let _: Request = read_frame(&mut server).await.unwrap().unwrap();
        // Mantener el extremo abierto sin competir con otro temporizador de prueba.
        std::future::pending::<()>().await;
    };
    let caller = async {
        let mut client = Client::connect(reader, writer).await.unwrap();
        assert!(
            timeout(Duration::from_millis(10), client.call(Operation::Ping))
                .await
                .is_err()
        );
        assert!(matches!(
            client.call(Operation::Ping).await,
            Err(ClientError::Closed)
        ));
    };
    tokio::select! {
        _ = peer => panic!("el proveedor de prueba no debe terminar"),
        _ = caller => {},
    }
}

#[tokio::test]
async fn un_servidor_no_puede_confirmar_otra_version_de_negociacion() {
    let (stream, mut server) = duplex(1024);
    let (reader, writer) = split(stream);
    let peer = async {
        let request: Request = read_frame(&mut server).await.unwrap().unwrap();
        write_frame(
            &mut server,
            &Response {
                id: request.id,
                outcome: Outcome::Ok(ResultData::Hello {
                    protocol_version: PROTOCOL_VERSION + 1,
                }),
            },
        )
        .await
        .unwrap();
    };
    let caller = async {
        assert!(matches!(
            Client::connect(reader, writer).await,
            Err(ClientError::UnexpectedResponse)
        ));
    };
    tokio::join!(peer, caller);
}
