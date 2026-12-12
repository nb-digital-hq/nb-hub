//! Ensayos aislados de nb-protocol; las respuestas de fixtures no se anuncian como capacidades reales.

use nb_protocol::host::{AdminOutcome, Authenticate, Credential};

#[test]
fn las_credenciales_no_exponen_su_valor_en_debug_de_mensajes() {
    let value = "a".repeat(64);
    let credential = Credential::from_secret(value.clone()).unwrap();
    let auth = Authenticate {
        credential: credential.clone(),
    };
    assert!(!format!("{auth:?}").contains(&value));
    let outcome = AdminOutcome::Granted {
        grant_id: 1,
        credential,
        expires_in_seconds: 900,
    };
    assert!(!format!("{outcome:?}").contains(&value));
}

#[test]
fn solo_se_admiten_credenciales_del_formato_canonico() {
    for value in [
        String::new(),
        "0".repeat(63),
        "0".repeat(65),
        "g".repeat(64),
        "A".repeat(64),
    ] {
        assert!(Credential::from_secret(value.clone()).is_none());
        let json = serde_json::to_string(&value).unwrap();
        assert!(serde_json::from_str::<Credential>(&json).is_err());
    }
    let value = "a".repeat(64);
    let credential: Credential =
        serde_json::from_str(&serde_json::to_string(&value).unwrap()).unwrap();
    assert_eq!(credential.expose_secret(), value);
}
