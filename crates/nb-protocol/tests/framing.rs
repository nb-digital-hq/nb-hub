//! Ensayos aislados de nb-protocol; las respuestas de fixtures no se anuncian como capacidades reales.

use nb_protocol::{
    MAX_FRAME_BYTES, Operation, Request,
    frame::{FrameError, read_frame, write_frame},
};
use tokio::io::{AsyncWriteExt, duplex};

#[tokio::test]
async fn eof_entre_mensajes_es_cierre_normal() {
    assert!(
        read_frame::<_, Request>(&mut &b""[..])
            .await
            .unwrap()
            .is_none()
    );
}

#[tokio::test]
async fn eof_en_cabecera_o_cuerpo_es_truncamiento() {
    for bytes in [vec![0], vec![0, 0, 0], vec![0, 0, 0, 3, b'{']] {
        assert!(matches!(
            read_frame::<_, Request>(&mut bytes.as_slice()).await,
            Err(FrameError::Truncated)
        ));
    }
}

#[tokio::test]
async fn la_longitud_se_valida_antes_de_reservar_el_cuerpo() {
    for length in [0, MAX_FRAME_BYTES as u32 + 1, u32::MAX] {
        let header = length.to_be_bytes();
        assert!(matches!(
            read_frame::<_, Request>(&mut header.as_slice()).await,
            Err(FrameError::InvalidLength)
        ));
    }
}

#[tokio::test]
async fn json_invalido_no_revela_el_contenido_en_el_error() {
    let bytes = b"\x00\x00\x00\x06SECRET";
    let error = read_frame::<_, Request>(&mut &bytes[..]).await.unwrap_err();
    assert_eq!(error.to_string(), "INVALID_JSON_MESSAGE");
    assert!(!format!("{error:?}").contains("SECRET"));
}

#[tokio::test]
async fn los_frames_concatenados_se_leen_sin_mezclarse() {
    let mut bytes = Vec::new();
    for id in 1..=3 {
        write_frame(
            &mut bytes,
            &Request {
                id,
                operation: Operation::Ping,
            },
        )
        .await
        .unwrap();
    }
    let mut input = bytes.as_slice();
    for id in 1..=3 {
        assert_eq!(
            read_frame::<_, Request>(&mut input)
                .await
                .unwrap()
                .unwrap()
                .id,
            id
        );
    }
    assert!(
        read_frame::<_, Request>(&mut input)
            .await
            .unwrap()
            .is_none()
    );
}

#[tokio::test]
async fn fragmentar_la_transmision_no_cambia_el_mensaje() {
    let expected = Request {
        id: 1,
        operation: Operation::Ping,
    };
    let mut encoded = Vec::new();
    write_frame(&mut encoded, &expected).await.unwrap();
    let (mut writer, mut reader) = duplex(1);
    let sending = async {
        for byte in encoded {
            writer.write_all(&[byte]).await.unwrap();
        }
    };
    let receiving = read_frame::<_, Request>(&mut reader);
    let (_, received) = tokio::join!(sending, receiving);
    assert_eq!(received.unwrap(), Some(expected));
}

#[tokio::test]
async fn un_mensaje_saliente_grande_no_escribe_un_frame_parcial() {
    let mut output = Vec::new();
    let error = write_frame(&mut output, &"x".repeat(MAX_FRAME_BYTES))
        .await
        .unwrap_err();
    assert!(matches!(error, FrameError::InvalidLength));
    assert!(output.is_empty());
}

#[tokio::test]
async fn el_limite_inclusivo_se_aplica_al_json_serializado() {
    let mut output = Vec::new();
    let value = "x".repeat(MAX_FRAME_BYTES - 2);
    write_frame(&mut output, &value).await.unwrap();
    assert_eq!(output.len(), MAX_FRAME_BYTES + 4);
    assert_eq!(
        read_frame::<_, String>(&mut output.as_slice())
            .await
            .unwrap(),
        Some(value)
    );
}
