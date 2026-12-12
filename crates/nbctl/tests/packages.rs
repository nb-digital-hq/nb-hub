//! Ensayos aislados de nbctl; las respuestas de fixtures no se anuncian como capacidades reales.

use std::process::Command;

fn command() -> Command {
    Command::new(env!("CARGO_BIN_EXE_nbctl"))
}

#[test]
fn catalogo_cli_es_json_y_publica_books() {
    let output = command().args(["packages", "catalog"]).output().unwrap();
    assert!(output.status.success());
    assert!(output.stderr.is_empty());
    let value: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(value["artifacts"].as_array().unwrap().len(), 15);
    assert!(value["unavailable"].as_array().unwrap().is_empty());
    let books = value["artifacts"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|a| a["app"] == "nb.books")
        .count();
    assert_eq!(books, 4);
}
#[test]
fn argumentos_invalidos_no_crean_cache_ni_acceden_a_la_red() {
    let temp = tempfile::tempdir().unwrap();
    let cache = temp.path().join("absent");
    let output = command()
        .args(["packages", "prepare", "inventado"])
        .arg(&cache)
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert_eq!(
        String::from_utf8(output.stderr).unwrap().trim(),
        "PACKAGE_UNKNOWN"
    );
    assert!(!cache.exists());
    for limit in ["0", "no-numero", "-1"] {
        let output = command()
            .args(["packages", "prepare", "sound-linux-x64-tar-v1.0.0"])
            .arg(&cache)
            .args(["--pause-after", limit])
            .output()
            .unwrap();
        assert!(!output.status.success());
        assert!(!cache.exists());
    }
}
#[test]
fn verificar_ausente_no_confirma_un_paquete_y_discard_es_idempotente() {
    let temp = tempfile::tempdir().unwrap();
    let cache = temp.path().join("cache");
    let output = command()
        .args(["packages", "verify", "sound-linux-x64-tar-v1.0.0"])
        .arg(&cache)
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert_eq!(
        String::from_utf8(output.stderr).unwrap().trim(),
        "PACKAGE_NOT_VERIFIED"
    );
    for _ in 0..2 {
        let output = command()
            .args(["packages", "discard", "sound-linux-x64-tar-v1.0.0"])
            .arg(&cache)
            .output()
            .unwrap();
        assert!(output.status.success());
        let value: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(value["state"], "absent");
    }
}
