//! Ensayos aislados de nbctl; las respuestas de fixtures no se anuncian como capacidades reales.

use std::{fs, process::Command};
#[test]
fn argumentos_o_contenidos_no_autenticados_no_se_confirman() {
    let command = || Command::new(env!("CARGO_BIN_EXE_nbctl"));
    let missing = command().args(["catalogs", "verify"]).output().unwrap();
    assert!(!missing.status.success());
    assert!(missing.stdout.is_empty());
    let temp = tempfile::tempdir().unwrap();
    let payload = temp.path().join("catalog.json");
    let proof = temp.path().join("catalog.sig");
    fs::write(&payload, b"{}").unwrap();
    fs::write(&proof, b"not-a-signature").unwrap();
    let invalid = command()
        .args(["catalogs", "verify"])
        .arg(&payload)
        .arg(&proof)
        .output()
        .unwrap();
    assert!(!invalid.status.success());
    assert!(invalid.stdout.is_empty());
    assert_eq!(
        String::from_utf8(invalid.stderr).unwrap().trim(),
        "PACKAGE_METADATA_INVALID"
    );
    fs::write(&payload, vec![b' '; 65537]).unwrap();
    let oversized = command()
        .args(["catalogs", "verify"])
        .arg(&payload)
        .arg(&proof)
        .output()
        .unwrap();
    assert!(!oversized.status.success());
    assert!(oversized.stdout.is_empty());
    assert_eq!(
        String::from_utf8(oversized.stderr).unwrap().trim(),
        "PACKAGE_METADATA_INVALID"
    );
}
#[cfg(unix)]
#[test]
fn no_se_abre_un_enlace_como_catalogo_seleccionado() {
    let temp = tempfile::tempdir().unwrap();
    let payload = temp.path().join("catalog.json");
    let proof = temp.path().join("catalog.sig");
    fs::write(&proof, b"{}").unwrap();
    std::os::unix::fs::symlink(&proof, &payload).unwrap();
    let result = Command::new(env!("CARGO_BIN_EXE_nbctl"))
        .args(["catalogs", "verify"])
        .arg(&payload)
        .arg(&proof)
        .output()
        .unwrap();
    assert!(!result.status.success());
    assert_eq!(
        String::from_utf8(result.stderr).unwrap().trim(),
        "PACKAGE_METADATA_INVALID"
    );
}
