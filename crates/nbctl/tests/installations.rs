//! Ensayos aislados de nbctl; las respuestas de fixtures no se anuncian como capacidades reales.

use std::process::Command;

fn command() -> Command {
    Command::new(env!("CARGO_BIN_EXE_nbctl"))
}

#[test]
fn un_paquete_sin_contrato_o_id_desconocido_no_crea_almacen_ni_descarga() {
    let temp = tempfile::tempdir().unwrap();
    let cache = temp.path().join("cache");
    let store = temp.path().join("installations");
    for (id, expected) in [
        ("inventado", "PACKAGE_UNKNOWN"),
        ("sound-linux-x64-deb-v1.0.0", "INSTALLATION_UNSUPPORTED"),
    ] {
        let output = command()
            .args(["installations", "install", id])
            .arg(&cache)
            .arg(&store)
            .output()
            .unwrap();
        assert!(!output.status.success());
        #[cfg(target_os = "linux")]
        assert_eq!(String::from_utf8(output.stderr).unwrap().trim(), expected);
        #[cfg(not(target_os = "linux"))]
        {
            let _ = expected;
            assert_eq!(
                String::from_utf8(output.stderr).unwrap().trim(),
                "INSTALLATION_UNSUPPORTED"
            );
        }
        assert!(!cache.exists());
        assert!(!store.exists());
    }
}

#[cfg(target_os = "linux")]
#[test]
fn consultar_y_quitar_ausente_es_idempotente_y_no_confirma_apps_inexistentes() {
    let temp = tempfile::tempdir().unwrap();
    let store = temp.path().join("installations");
    for operation in ["status", "uninstall", "uninstall", "status"] {
        let output = command()
            .args(["installations", operation])
            .arg(&store)
            .output()
            .unwrap();
        assert!(output.status.success());
        assert!(output.stderr.is_empty());
        let value: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(value["state"], "absent");
    }
}
