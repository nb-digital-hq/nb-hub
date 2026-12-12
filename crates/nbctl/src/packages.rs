//! Consumidor de desarrollo que opera dominios por interfaces explícitas sin leer datos privados de apps.

use nb_distribution::{Cache, CacheState, CancellationToken, Downloader};
use std::{ffi::OsString, path::Path};
const USAGE: &str = "USAGE: nbctl packages <catalog|status|verify|prepare|discard> [artifact-id cache-directory] [--pause-after bytes] [--metadata-root directory]";

/// Controla preparación, pausa y verificación de paquetes autenticados.
///
/// # Errors
///
/// Devuelve códigos estables ante argumentos inválidos, transporte cerrado o rechazo del dominio solicitado.
pub async fn run(mut args: Vec<OsString>) -> Result<(), &'static str> {
    let metadata = super::catalog_options::metadata_arg(&mut args)?;
    let app = super::catalog_options::app_arg(&mut args)?;
    let command = args.first().and_then(|a| a.to_str()).ok_or(USAGE)?;
    if command == "catalog" && args.len() == 1 {
        let catalog = super::catalog_options::load(app, metadata.as_deref(), None, None)?;
        println!(
            "{}",
            serde_json::to_string(&catalog).map_err(|_| "SERIALIZATION_ERROR")?
        );
        return Ok(());
    }
    if !matches!(command, "prepare" | "verify" | "status" | "discard")
        || !matches!(args.len(), 3 | 5)
        || (args.len() == 5 && command != "prepare")
    {
        return Err(USAGE);
    }
    let catalog = super::catalog_options::load(app, metadata.as_deref(), None, args[1].to_str())?;
    let artifact = catalog
        .artifact(args[1].to_str().ok_or(USAGE)?)
        .map_err(code)?;
    let pause = if args.len() == 5 {
        if args[3] != "--pause-after" {
            return Err(USAGE);
        }
        Some(
            args[4]
                .to_str()
                .and_then(|s| s.parse::<u64>().ok())
                .filter(|n| *n > 0)
                .ok_or(USAGE)?,
        )
    } else {
        None
    };
    let cache = Cache::open(Path::new(&args[2])).map_err(code)?;
    let state = match command {
        "discard" => {
            cache.discard(artifact).map_err(code)?;
            CacheState::Absent
        }
        "prepare" => {
            let cancel = CancellationToken::new();
            let signal = cancel.clone();
            let waiter = tokio::spawn(async move {
                if tokio::signal::ctrl_c().await.is_ok() {
                    signal.cancel();
                }
            });
            let mut last_progress: Option<u64> = None;
            let result = Downloader::new()
                .map_err(code)?
                .prepare(artifact, &cache, &cancel, |p| {
                    if last_progress.is_none_or(|n| p.bytes.saturating_sub(n) >= 4 * 1024 * 1024)
                        || p.bytes == p.total
                    {
                        eprintln!("PACKAGE_PROGRESS {}/{}", p.bytes, p.total);
                        last_progress = Some(p.bytes);
                    }
                    if pause.is_some_and(|n| p.bytes >= n) {
                        cancel.cancel();
                    }
                })
                .await;
            waiter.abort();
            result.map_err(code)?
        }
        _ => cache.status(artifact).map_err(code)?,
    };
    if command == "verify" && !matches!(state, CacheState::Ready { .. }) {
        return Err("PACKAGE_NOT_VERIFIED");
    }
    println!(
        "{}",
        serde_json::to_string(&state).map_err(|_| "SERIALIZATION_ERROR")?
    );
    Ok(())
}
/// Convierte un fallo de distribución a un código estable sin datos de entrada.
pub(crate) fn code(error: nb_distribution::Error) -> &'static str {
    use nb_distribution::Error::*;
    match error {
        HubRelease => "HUB_RELEASE_INVALID",
        Catalog => "PACKAGE_CATALOG_INVALID",
        Metadata => "PACKAGE_METADATA_INVALID",
        MetadataExpired => "PACKAGE_METADATA_EXPIRED",
        MetadataRollback => "PACKAGE_METADATA_ROLLBACK",
        MetadataLimit => "PACKAGE_METADATA_LIMIT",
        Preparation => "PACKAGE_PREPARATION_INVALID",
        Unknown => "PACKAGE_UNKNOWN",
        UnsafeCache => "PACKAGE_CACHE_UNSAFE",
        Busy => "PACKAGE_CACHE_BUSY",
        Io => "PACKAGE_IO_FAILED",
        Network => "PACKAGE_NETWORK_FAILED",
        Http => "PACKAGE_HTTP_INVALID",
        Integrity => "PACKAGE_INTEGRITY_FAILED",
        Paused => "PACKAGE_PAUSED",
        UnsupportedInstallation => "INSTALLATION_UNSUPPORTED",
        InstallationInUse => "INSTALLATION_IN_USE",
        InvalidInstallation => "INSTALLATION_RECORD_INVALID",
        Downgrade => "INSTALLATION_DOWNGRADE_REJECTED",
        UnsafeArchive => "INSTALLATION_ARCHIVE_UNSAFE",
    }
}
