//! Ensayos aislados de nb-protocol; las respuestas de fixtures no se anuncian como capacidades reales.

use nb_protocol::{attachment::PrivatePath, host::AdminOperation};

#[test]
fn los_registros_administrativos_no_exponen_la_ruta_de_identidad() {
    let marker = "fixture-private-identity";
    let operation = AdminOperation::ConfigureIdentity {
        directory: PrivatePath::new(std::path::PathBuf::from(marker)),
    };
    let debug = format!("{operation:?}");
    assert!(!debug.contains(marker));
    assert!(debug.contains("<redacted>"));
    // La ruta sí viaja por la tubería privada tipada, nunca por el catálogo público.
    let wire = serde_json::to_vec(&operation).unwrap();
    let recovered: AdminOperation = serde_json::from_slice(&wire).unwrap();
    assert!(
        matches!(recovered, AdminOperation::ConfigureIdentity { directory } if directory.as_path() == std::path::Path::new(marker))
    );
}
