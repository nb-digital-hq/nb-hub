//! Consumidor de desarrollo que opera dominios por interfaces explícitas sin leer datos privados de apps.

use nb_distribution::{OwnerCatalog, verify_owner_catalog};
use std::{ffi::OsString, fs::File, io::Read, path::Path};
const USAGE: &str = "USAGE: nbctl catalogs <verify json signature|status metadata-root|refresh metadata-root|accept metadata-root json signature> [--app nb.sound|nb.books|nb.selfcare]";
use super::catalog_options::now;
fn read(path: &Path, limit: u64) -> Result<Vec<u8>, &'static str> {
    let metadata = std::fs::symlink_metadata(path).map_err(|_| "PACKAGE_IO_FAILED")?;
    if !metadata.is_file() || metadata.len() > limit {
        return Err("PACKAGE_METADATA_INVALID");
    }
    let mut data = Vec::new();
    File::open(path)
        .and_then(|f| f.take(limit + 1).read_to_end(&mut data))
        .map_err(|_| "PACKAGE_IO_FAILED")?;
    if data.len() as u64 > limit {
        return Err("PACKAGE_METADATA_INVALID");
    }
    Ok(data)
}
fn verify(app: &str, payload: &Path, proof: &Path) -> Result<OwnerCatalog, &'static str> {
    let payload = read(payload, 65536)?;
    let proof = read(proof, 4096)?;
    verify_owner_catalog(
        app,
        &payload,
        std::str::from_utf8(&proof).map_err(|_| "PACKAGE_METADATA_INVALID")?,
    )
    .map_err(super::packages::code)
}
/// Consulta y conserva evidencia editorial con autorización explícita de red.
///
/// # Errors
///
/// Devuelve códigos estables ante argumentos inválidos, transporte cerrado o rechazo del dominio solicitado.
pub async fn run(mut args: Vec<OsString>) -> Result<(), &'static str> {
    let app = super::catalog_options::app_arg(&mut args)?;
    if args.len() == 3 && args[0] == "verify" {
        let owner = verify(app, Path::new(&args[1]), Path::new(&args[2]))?;
        let catalog = owner
            .current_catalog(now()?)
            .map_err(super::packages::code)?;
        println!(
            "{}",
            serde_json::json!({"state":"verified","owner":app,"version":owner.version(),
            "issuedAt":owner.issued_at(),"expiresAt":owner.expires_at(),"sha256":owner.digest(),"artifacts":catalog.artifacts.len()})
        );
        return Ok(());
    }
    if (args.len() == 2 && matches!(args[0].to_str(), Some("refresh" | "status")))
        || (args.len() == 4 && args[0] == "accept")
    {
        #[cfg(target_os = "linux")]
        {
            let path = Path::new(&args[1]);
            if args[0] == "status" {
                let (catalog, info) = nb_distribution::MetadataStore::open_for(path, app)
                    .and_then(|s| s.load(now().map_err(|_| nb_distribution::Error::Metadata)?, &[]))
                    .map_err(super::packages::code)?;
                println!(
                    "{}",
                    serde_json::json!({"state":if info.is_some(){"known"}else{"absent"},"metadata":info,
                    "offer":catalog.managed_artifact(app,"linux",std::env::consts::ARCH).map(|a|a.version())})
                );
            } else {
                let owner = if args[0] == "accept" {
                    verify(app, Path::new(&args[2]), Path::new(&args[3]))?
                } else {
                    nb_distribution::Downloader::new()
                        .map_err(super::packages::code)?
                        .owner_catalog(app)
                        .await
                        .map_err(super::packages::code)?
                };
                let info = nb_distribution::MetadataStore::open_for(path, app)
                    .and_then(|s| {
                        s.accept(&owner, now().map_err(|_| nb_distribution::Error::Metadata)?)
                    })
                    .map_err(super::packages::code)?;
                println!(
                    "{}",
                    serde_json::json!({"state":"accepted","metadata":info})
                );
            }
            return Ok(());
        }
        #[cfg(not(target_os = "linux"))]
        return Err("PACKAGE_METADATA_UNSUPPORTED");
    }
    Err(USAGE)
}
