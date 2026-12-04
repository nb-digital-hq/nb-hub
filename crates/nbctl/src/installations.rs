//! Consumidor de desarrollo que opera dominios por interfaces explícitas sin leer datos privados de apps.

use std::ffi::OsString;
const USAGE: &str = "USAGE: nbctl installations <status root|uninstall root|install artifact-id cache root> [--metadata-root directory] [--app nb.sound|nb.books|nb.selfcare]";

/// Ejecuta operaciones explícitas sobre binarios administrados por usuario.
///
/// # Errors
///
/// Devuelve códigos estables ante argumentos inválidos, transporte cerrado o rechazo del dominio solicitado.
pub fn run(mut args: Vec<OsString>) -> Result<(), &'static str> {
    let metadata = super::catalog_options::metadata_arg(&mut args)?;
    let app = super::catalog_options::app_arg(&mut args)?;
    let command = args.first().and_then(|v| v.to_str()).ok_or(USAGE)?;
    if !matches!(
        (command, args.len()),
        ("status" | "uninstall", 2) | ("install", 4)
    ) {
        return Err(USAGE);
    }
    #[cfg(target_os = "linux")]
    {
        use nb_distribution::{Cache, InstallationStore};
        use std::path::Path;
        let catalog = super::catalog_options::load(
            app,
            metadata.as_deref(),
            None,
            if command == "install" {
                args[1].to_str()
            } else {
                None
            },
        )?;
        let artifact = if command == "install" {
            let artifact = catalog
                .artifact(args[1].to_str().ok_or(USAGE)?)
                .map_err(super::packages::code)?;
            if !artifact.supports_managed_installation()
                || artifact.platform() != std::env::consts::OS
                || artifact.architecture() != std::env::consts::ARCH
            {
                return Err("INSTALLATION_UNSUPPORTED");
            }
            Some(artifact.clone())
        } else {
            None
        };
        let root = if command == "install" {
            &args[3]
        } else {
            &args[1]
        };
        let catalog = super::catalog_options::load(
            app,
            metadata.as_deref(),
            Some(Path::new(root)),
            artifact.as_ref().map(|a| a.id()),
        )?;
        let store =
            InstallationStore::open_for(Path::new(root), app).map_err(super::packages::code)?;
        let state = match artifact {
            Some(artifact) => store.install(
                &catalog,
                &artifact,
                &Cache::open(Path::new(&args[2])).map_err(super::packages::code)?,
            ),
            None if command == "uninstall" => store.uninstall(&catalog),
            None => store.status(&catalog),
        }
        .map_err(super::packages::code)?;
        println!(
            "{}",
            serde_json::to_string(&state).map_err(|_| "SERIALIZATION_ERROR")?
        );
        Ok(())
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = (app, metadata);
        Err("INSTALLATION_UNSUPPORTED")
    }
}
