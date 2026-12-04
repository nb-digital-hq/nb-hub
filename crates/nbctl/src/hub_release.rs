//! Consumidor de desarrollo que opera dominios por interfaces explícitas sin leer datos privados de apps.

use std::{ffi::OsString, fs::File, io::Read, path::Path};
const USAGE: &str = "USAGE: nbctl hub-release verify manifest signature directory [filename]";
fn read(path: &Path, limit: u64) -> Result<Vec<u8>, &'static str> {
    if !std::fs::symlink_metadata(path)
        .map_err(|_| "PACKAGE_IO_FAILED")?
        .is_file()
    {
        return Err("HUB_RELEASE_INVALID");
    }
    let mut bytes = Vec::new();
    File::open(path)
        .and_then(|f| f.take(limit + 1).read_to_end(&mut bytes))
        .map_err(|_| "PACKAGE_IO_FAILED")?;
    if bytes.len() as u64 > limit {
        return Err("HUB_RELEASE_INVALID");
    }
    Ok(bytes)
}
/// Verifica un manifiesto editorial del Hub sin tratarlo como instalación.
///
/// # Errors
///
/// Devuelve códigos estables ante argumentos inválidos, transporte cerrado o rechazo del dominio solicitado.
pub fn run(args: Vec<OsString>) -> Result<(), &'static str> {
    if !(args.len() == 4 || args.len() == 5) || args[0] != "verify" {
        return Err(USAGE);
    }
    let body = read(Path::new(&args[1]), 65536)?;
    let proof = read(Path::new(&args[2]), 4096)?;
    let release = nb_distribution::verify_hub_release(
        &body,
        std::str::from_utf8(&proof).map_err(|_| "HUB_RELEASE_INVALID")?,
    )
    .map_err(|_| "HUB_RELEASE_INVALID")?;
    let selected = args.get(4).map(|s| s.to_str().ok_or(USAGE)).transpose()?;
    let checked = release
        .verify_files(Path::new(&args[3]), selected)
        .map_err(|_| "HUB_RELEASE_INVALID")?;
    println!(
        "{}",
        serde_json::json!({"state":"verified","product":"nb.hub","version":release.version(),"commit":release.commit(),"artifacts":checked})
    );
    Ok(())
}
