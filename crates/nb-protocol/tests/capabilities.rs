//! Ensayos aislados de nb-protocol; las respuestas de fixtures no se anuncian como capacidades reales.

use nb_protocol::{
    MAX_REQUEST_ID,
    capability::{Epoch, Identifier, ResourceKey, Revision, Sequence, Snapshot},
};

#[test]
fn las_secuencias_son_exactas_en_javascript_y_no_desbordan() {
    assert!(Sequence::try_from(MAX_REQUEST_ID + 1).is_err());
    assert!(
        Sequence::try_from(MAX_REQUEST_ID)
            .unwrap()
            .checked_next()
            .is_none()
    );
    assert!(serde_json::from_str::<Sequence>("-1").is_err());
    assert_eq!(serde_json::to_string(&Sequence::ZERO).unwrap(), "0");
}

#[test]
fn identificadores_y_epocas_se_validan_tambien_al_deserializar() {
    for value in ["", "A title", "../file", "app/id"] {
        assert!(
            serde_json::from_str::<Identifier>(&serde_json::to_string(value).unwrap()).is_err()
        );
    }
    for value in [
        "",
        "0",
        "GGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGG",
        "000000000000000000000000000000000",
    ] {
        assert!(serde_json::from_str::<Epoch>(&serde_json::to_string(value).unwrap()).is_err());
    }
}

#[test]
fn los_datos_de_la_instantanea_no_aparecen_en_debug() {
    let key: ResourceKey = serde_json::from_str(r#"{"app_id":"nb.test","installation_id":"fixture","capability_id":"counter","major_version":1,"resource_id":"primary"}"#).unwrap();
    let snapshot = Snapshot {
        key,
        revision: Revision {
            epoch: Epoch::try_from("0".repeat(32)).unwrap(),
            sequence: Sequence::ZERO,
        },
        value: "CONTENIDO_PRIVADO",
    };
    assert!(!format!("{snapshot:?}").contains("CONTENIDO_PRIVADO"));
}

#[test]
fn la_version_mayor_de_capacidad_no_puede_ser_cero() {
    assert!(serde_json::from_str::<ResourceKey>(r#"{"app_id":"nb.test","installation_id":"fixture","capability_id":"counter","major_version":0,"resource_id":"primary"}"#).is_err());
}
