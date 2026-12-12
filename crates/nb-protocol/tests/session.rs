//! Ensayos aislados de nb-protocol; las respuestas de fixtures no se anuncian como capacidades reales.

use nb_protocol::{
    ErrorCode, MAX_REQUEST_ID, Operation, Outcome, PROTOCOL_VERSION, Request, ResultData, Session,
};

fn hello() -> Request {
    Request {
        id: 1,
        operation: Operation::Hello {
            protocol_version: PROTOCOL_VERSION,
        },
    }
}

#[test]
fn no_se_admiten_operaciones_antes_de_negociar() {
    for operation in [
        Operation::Ping,
        Operation::ListCapabilities,
        Operation::Shutdown,
    ] {
        let t = Session::default().handle(Request { id: 1, operation });
        assert!(t.close);
        assert_eq!(
            t.response.outcome,
            Outcome::Error(ErrorCode::HandshakeRequired)
        );
    }
}

#[test]
fn version_incompatible_cierra_la_sesion() {
    let t = Session::default().handle(Request {
        id: 1,
        operation: Operation::Hello {
            protocol_version: PROTOCOL_VERSION + 1,
        },
    });
    assert!(t.close);
    assert_eq!(
        t.response.outcome,
        Outcome::Error(ErrorCode::IncompatibleVersion)
    );
}

#[test]
fn no_se_anuncian_apps_ni_capacidades_ficticias() {
    let mut session = Session::default();
    assert!(!session.handle(hello()).close);
    let t = session.handle(Request {
        id: 2,
        operation: Operation::ListCapabilities,
    });
    assert_eq!(
        t.response.outcome,
        Outcome::Ok(ResultData::Capabilities {
            capabilities: vec![]
        })
    );
}

#[test]
fn identificadores_repetidos_o_anteriores_cierran_la_sesion() {
    for id in [1, 2] {
        let mut session = Session::default();
        session.handle(hello());
        session.handle(Request {
            id: 2,
            operation: Operation::Ping,
        });
        let t = session.handle(Request {
            id,
            operation: Operation::Ping,
        });
        assert!(t.close);
        assert_eq!(
            t.response.outcome,
            Outcome::Error(ErrorCode::RequestIdOutOfOrder)
        );
    }
}

#[test]
fn identificadores_fuera_del_rango_interoperable_se_rechazan() {
    for id in [0, MAX_REQUEST_ID + 1, u64::MAX] {
        let t = Session::default().handle(Request {
            id,
            operation: Operation::Ping,
        });
        assert!(t.close);
        assert_eq!(
            t.response.outcome,
            Outcome::Error(ErrorCode::InvalidRequestId)
        );
    }
}

#[test]
fn no_se_puede_renegociar_en_una_sesion_abierta() {
    let mut session = Session::default();
    session.handle(hello());
    let t = session.handle(Request { id: 2, ..hello() });
    assert!(t.close);
    assert_eq!(
        t.response.outcome,
        Outcome::Error(ErrorCode::AlreadyNegotiated)
    );
}

#[test]
fn cierre_explicito_se_confirma_antes_de_cerrar() {
    let mut session = Session::default();
    session.handle(hello());
    let t = session.handle(Request {
        id: 2,
        operation: Operation::Shutdown,
    });
    assert_eq!(t.response.id, 2);
    assert_eq!(t.response.outcome, Outcome::Ok(ResultData::ShuttingDown));
    assert!(t.close);
}

#[test]
fn los_campos_aditivos_se_ignoran_pero_los_metodos_desconocidos_se_rechazan() {
    let request: Request = serde_json::from_str(
        r#"{"id":1,"method":"hello","params":{"protocol_version":1,"future":true},"future":true}"#,
    )
    .unwrap();
    assert_eq!(request, hello());
    assert!(serde_json::from_str::<Request>(r#"{"id":1,"method":"execute_sql"}"#).is_err());
}
