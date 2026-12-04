//! Consumidor de desarrollo que opera dominios por interfaces explícitas sin leer datos privados de apps.

use nb_distribution::Catalog;
use std::{
    ffi::OsString,
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};
/// Obtiene el instante usado para evaluar la vigencia del catálogo firmado.
///
/// # Errors
///
/// Devuelve códigos estables ante argumentos inválidos, transporte cerrado o rechazo del dominio solicitado.
pub fn now() -> Result<u64, &'static str> {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|t| t.as_secs())
        .map_err(|_| "PACKAGE_METADATA_INVALID")
}
/// Interpreta la ubicación explícita del almacén de metadatos del CLI.
///
/// # Errors
///
/// Devuelve códigos estables ante argumentos inválidos, transporte cerrado o rechazo del dominio solicitado.
pub fn metadata_arg(args: &mut Vec<OsString>) -> Result<Option<PathBuf>, &'static str> {
    let Some(index) = args.iter().position(|a| a == "--metadata-root") else {
        return Ok(None);
    };
    if index + 1 >= args.len() || args.iter().filter(|a| *a == "--metadata-root").count() != 1 {
        return Err("USAGE: --metadata-root <directory>");
    }
    let path = PathBuf::from(args.remove(index + 1));
    args.remove(index);
    Ok(Some(path))
}
/// `--app <id>`: la aplicación sobre la que se opera. Por omisión, Sound.
///
/// # Errors
///
/// Devuelve códigos estables ante argumentos inválidos, transporte cerrado o rechazo del dominio solicitado.
pub fn app_arg(args: &mut Vec<OsString>) -> Result<&'static str, &'static str> {
    let Some(index) = args.iter().position(|a| a == "--app") else {
        return Ok("nb.sound");
    };
    if index + 1 >= args.len() {
        return Err("USAGE: --app <nb.sound|nb.books|nb.selfcare>");
    }
    let id = args.remove(index + 1);
    args.remove(index);
    nb_distribution::managed_apps()
        .into_iter()
        .find(|a| id == *a)
        .ok_or("INSTALLATION_UNSUPPORTED")
}
///
/// # Errors
///
/// Falla si la evidencia no puede leerse, validarse o recuperarse del almacén propio.
pub fn load(
    app: &str,
    metadata: Option<&Path>,
    installations: Option<&Path>,
    target: Option<&str>,
) -> Result<Catalog, &'static str> {
    let Some(metadata) = metadata else {
        return Catalog::bundled().map_err(super::packages::code);
    };
    #[cfg(target_os = "linux")]
    {
        let required = installations
            .map(|root| {
                nb_distribution::InstallationStore::open_for(root, app)
                    .and_then(|s| s.required_artifacts())
            })
            .transpose()
            .map_err(super::packages::code)?
            .unwrap_or_default();
        let store = nb_distribution::MetadataStore::open_for(metadata, app)
            .map_err(super::packages::code)?;
        let mut catalog = store
            .load(now()?, &required)
            .map_err(super::packages::code)?
            .0;
        if let Some(id) = target
            && catalog.artifact(id).is_err()
        {
            catalog
                .artifacts
                .push(store.lookup(id).map_err(super::packages::code)?);
        }
        Ok(catalog)
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = (app, metadata, installations, target);
        Err("PACKAGE_METADATA_UNSUPPORTED")
    }
}
