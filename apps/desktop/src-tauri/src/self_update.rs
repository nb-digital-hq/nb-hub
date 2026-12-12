//! Actualización propia: la autoridad editorial permanece en la clave de Hub.
use serde::Serialize;
use std::{path::Path, sync::Mutex, time::Duration};
use tauri::{
    State,
    utils::{config::BundleType, platform::bundle_type},
};
use tauri_plugin_dialog::DialogExt;
use tauri_plugin_updater::{Update, UpdaterExt};

const ENDPOINT: &str =
    "https://github.com/nb-digital-hq/nb-hub/releases/latest/download/hub-update.json";
const MAX_MANIFEST: usize = 64 * 1024;
const MAX_PACKAGE: usize = 1024 * 1024 * 1024;
type Result<T> = std::result::Result<T, &'static str>;
#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
/// Estado local de actualización propia; una oferta no equivale a instalación completada.
pub struct Status {
    current_version: &'static str,
    supported: bool,
    phase: &'static str,
    version: Option<String>,
    bytes: u64,
    total: Option<u64>,
}
struct Candidate {
    status: Status,
    update: Option<Update>,
    package: Option<Vec<u8>>,
}
/// Exclusión y candidato verificado del actualizador nativo del Hub.
pub struct SelfUpdate {
    operation: tokio::sync::Mutex<()>,
    candidate: Mutex<Candidate>,
}
impl Default for SelfUpdate {
    fn default() -> Self {
        Self {
            operation: tokio::sync::Mutex::new(()),
            candidate: Mutex::new(Candidate {
                status: Status {
                    current_version: env!("CARGO_PKG_VERSION"),
                    supported: supported_bundle(),
                    phase: "idle",
                    version: None,
                    bytes: 0,
                    total: None,
                },
                update: None,
                package: None,
            }),
        }
    }
}
fn supported_installation(
    bundle: Option<BundleType>,
    portable_tar: bool,
    appimage_file: bool,
) -> bool {
    if portable_tar {
        return false;
    }
    match bundle {
        Some(BundleType::AppImage) => appimage_file,
        Some(
            BundleType::Deb
            | BundleType::Rpm
            | BundleType::Nsis
            | BundleType::Msi
            | BundleType::App
            | BundleType::Dmg,
        ) => true,
        None => false,
    }
}
fn supported_bundle() -> bool {
    let portable_tar = std::env::current_exe()
        .ok()
        .and_then(|path| path.parent().map(|parent| parent.join("nb-hub.portable")))
        .is_some_and(|path| path.exists());
    supported_installation(
        bundle_type(),
        portable_tar,
        std::env::var_os("APPIMAGE").is_some_and(|path| !path.is_empty()),
    )
}
fn allowed_url(url: &reqwest::Url) -> bool {
    url.scheme() == "https"
        && url.username().is_empty()
        && url.password().is_none()
        && url.port().is_none()
        && matches!(
            url.host_str(),
            Some(
                "github.com"
                    | "release-assets.githubusercontent.com"
                    | "objects.githubusercontent.com"
            )
        )
}
fn release_url(url: &reqwest::Url) -> bool {
    allowed_url(url)
        && url.host_str() == Some("github.com")
        && url
            .path()
            .starts_with("/nb-digital-hq/nb-hub/releases/download/v")
        && url.query().is_none()
        && url.fragment().is_none()
}
async fn fetch(url: reqwest::Url, maximum: usize, state: Option<&SelfUpdate>) -> Result<Vec<u8>> {
    if !allowed_url(&url) {
        return Err("HUB_UPDATE_SOURCE_INVALID");
    }
    let client = reqwest::Client::builder()
        .user_agent(concat!("NB-Hub/", env!("CARGO_PKG_VERSION")))
        .timeout(Duration::from_secs(180))
        .connect_timeout(Duration::from_secs(15))
        .redirect(reqwest::redirect::Policy::custom(|attempt| {
            if attempt.previous().len() < 5 && allowed_url(attempt.url()) {
                attempt.follow()
            } else {
                attempt.error("UPDATE_REDIRECT_REJECTED")
            }
        }))
        .build()
        .map_err(|_| "HUB_UPDATE_UNAVAILABLE")?;
    let mut response = client
        .get(url)
        .send()
        .await
        .map_err(|_| "HUB_UPDATE_UNAVAILABLE")?;
    if !response.status().is_success() {
        return Err("HUB_UPDATE_UNAVAILABLE");
    }
    let total = response.content_length();
    if total.is_some_and(|size| size > maximum as u64) {
        return Err("HUB_UPDATE_TOO_LARGE");
    }
    let mut bytes = Vec::new();
    while let Some(chunk) = response
        .chunk()
        .await
        .map_err(|_| "HUB_UPDATE_UNAVAILABLE")?
    {
        if bytes.len().saturating_add(chunk.len()) > maximum {
            return Err("HUB_UPDATE_TOO_LARGE");
        }
        bytes.extend_from_slice(&chunk);
        if let Some(state) = state {
            let mut candidate = state.candidate.lock().map_err(|_| "HUB_UPDATE_FAILED")?;
            candidate.status.bytes = bytes.len() as u64;
            candidate.status.total = total;
        }
    }
    Ok(bytes)
}
fn restore(app: &tauri::AppHandle, bytes: &[u8]) -> Result<Option<Update>> {
    if bytes.len() > MAX_MANIFEST {
        return Err("HUB_UPDATE_TOO_LARGE");
    }
    let manifest = serde_json::from_slice(bytes).map_err(|_| "HUB_UPDATE_MANIFEST_INVALID")?;
    let update = app
        .updater()
        .map_err(|_| "HUB_UPDATE_FAILED")?
        .restore_update(manifest)
        .map_err(|_| "HUB_UPDATE_MANIFEST_INVALID")?;
    if update
        .as_ref()
        .is_some_and(|update| !release_url(&update.download_url))
    {
        return Err("HUB_UPDATE_SOURCE_INVALID");
    }
    Ok(update)
}
fn set_candidate(
    state: &SelfUpdate,
    update: Option<Update>,
    package: Option<Vec<u8>>,
) -> Result<Status> {
    let mut candidate = state.candidate.lock().map_err(|_| "HUB_UPDATE_FAILED")?;
    candidate.status.phase = if package.is_some() {
        "ready"
    } else if update.is_some() {
        "available"
    } else {
        "current"
    };
    candidate.status.version = update.as_ref().map(|update| update.version.clone());
    candidate.update = update;
    candidate.package = package;
    Ok(candidate.status.clone())
}
#[tauri::command]
/// Consulta el estado del actualizador sin iniciar tráfico de red.
///
/// # Errors
///
/// Devuelve un código estable ante selección inválida, servicio no disponible o rechazo de la operación, sin datos privados.
pub fn hub_update_status(state: State<'_, SelfUpdate>) -> Result<Status> {
    Ok(state
        .candidate
        .lock()
        .map_err(|_| "HUB_UPDATE_FAILED")?
        .status
        .clone())
}
#[tauri::command]
/// Consulta explícitamente el manifiesto editorial con límites y firma obligatoria.
///
/// # Errors
///
/// Devuelve un código estable ante selección inválida, servicio no disponible o rechazo de la operación, sin datos privados.
pub async fn check_hub_update(
    consent: bool,
    app: tauri::AppHandle,
    state: State<'_, SelfUpdate>,
) -> Result<Status> {
    if !consent {
        return Err("NO_CONSENT");
    }
    let _operation = state.operation.try_lock().map_err(|_| "HUB_UPDATE_BUSY")?;
    // No invalidar una descarga verificada por una consulta nueva.
    if state
        .candidate
        .lock()
        .map_err(|_| "HUB_UPDATE_FAILED")?
        .package
        .is_some()
    {
        return Err("HUB_UPDATE_BUSY");
    }
    let bytes = fetch(
        ENDPOINT.parse().map_err(|_| "HUB_UPDATE_FAILED")?,
        MAX_MANIFEST,
        None,
    )
    .await?;
    set_candidate(&state, restore(&app, &bytes)?, None)
}
#[tauri::command]
/// Prepara el candidato autenticado con progreso y exclusión de operaciones.
///
/// # Errors
///
/// Devuelve un código estable ante selección inválida, servicio no disponible o rechazo de la operación, sin datos privados.
pub async fn prepare_hub_update(consent: bool, state: State<'_, SelfUpdate>) -> Result<Status> {
    if !consent {
        return Err("NO_CONSENT");
    }
    let _operation = state.operation.try_lock().map_err(|_| "HUB_UPDATE_BUSY")?;
    if !supported_bundle() {
        return Err("HUB_UPDATE_UNSUPPORTED");
    }
    let update = {
        let mut candidate = state.candidate.lock().map_err(|_| "HUB_UPDATE_FAILED")?;
        let update = candidate.update.clone().ok_or("HUB_UPDATE_NOT_SELECTED")?;
        candidate.status.phase = "downloading";
        candidate.status.bytes = 0;
        candidate.status.total = None;
        update
    };
    let result = fetch(update.download_url.clone(), MAX_PACKAGE, Some(&state)).await;
    match result {
        Ok(bytes) => {
            if update.verify(&bytes).is_err() {
                state
                    .candidate
                    .lock()
                    .map_err(|_| "HUB_UPDATE_FAILED")?
                    .status
                    .phase = "available";
                return Err("HUB_UPDATE_SIGNATURE_INVALID");
            }
            set_candidate(&state, Some(update), Some(bytes))
        }
        Err(error) => {
            state
                .candidate
                .lock()
                .map_err(|_| "HUB_UPDATE_FAILED")?
                .status
                .phase = "available";
            Err(error)
        }
    }
}
fn read_bounded(path: &Path, limit: usize) -> Result<Vec<u8>> {
    use std::io::Read;
    let file = std::fs::File::open(path).map_err(|_| "HUB_UPDATE_FILE_INVALID")?;
    if !file
        .metadata()
        .map_err(|_| "HUB_UPDATE_FILE_INVALID")?
        .is_file()
    {
        return Err("HUB_UPDATE_FILE_INVALID");
    }
    let mut bytes = Vec::new();
    file.take(limit as u64 + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| "HUB_UPDATE_FILE_INVALID")?;
    if bytes.len() > limit {
        return Err("HUB_UPDATE_TOO_LARGE");
    }
    Ok(bytes)
}
#[tauri::command]
/// Solicita un paquete local mediante diálogo nativo y verifica su identidad editorial.
///
/// # Errors
///
/// Devuelve un código estable ante selección inválida, servicio no disponible o rechazo de la operación, sin datos privados.
pub async fn choose_hub_update(
    app: tauri::AppHandle,
    state: State<'_, SelfUpdate>,
) -> Result<Option<Status>> {
    let _operation = state.operation.try_lock().map_err(|_| "HUB_UPDATE_BUSY")?;
    if !supported_bundle() {
        return Err("HUB_UPDATE_UNSUPPORTED");
    }
    let handle = app.clone();
    let chosen = tauri::async_runtime::spawn_blocking(move || {
        handle
            .dialog()
            .file()
            .add_filter(
                crate::resident::texto(
                    "Catálogo de actualización de NB Hub",
                    "NB Hub update catalog",
                    "Catálogo de atualização do NB Hub",
                ),
                &["json"],
            )
            .blocking_pick_file()
    })
    .await
    .map_err(|_| "HUB_UPDATE_FAILED")?;
    let Some(chosen) = chosen else {
        return Ok(None);
    };
    let path = chosen.into_path().map_err(|_| "HUB_UPDATE_FILE_INVALID")?;
    let (update, bytes) = tauri::async_runtime::spawn_blocking(move || {
        let manifest = read_bounded(&path, MAX_MANIFEST)?;
        let update = restore(&app, &manifest)?.ok_or("HUB_UPDATE_NOT_NEWER")?;
        let filename = update
            .download_url
            .path_segments()
            .and_then(|mut parts| parts.next_back())
            .ok_or("HUB_UPDATE_FILE_INVALID")?;
        // El nombre se deriva de la URL editorial, sin decodificar separadores de ruta.
        if filename.is_empty()
            || filename.contains(['%', '\\', ':'])
            || filename == "."
            || filename == ".."
        {
            return Err("HUB_UPDATE_FILE_INVALID");
        }
        let parent = path
            .parent()
            .ok_or("HUB_UPDATE_FILE_INVALID")?
            .canonicalize()
            .map_err(|_| "HUB_UPDATE_FILE_INVALID")?;
        let package = parent
            .join(filename)
            .canonicalize()
            .map_err(|_| "HUB_UPDATE_FILE_INVALID")?;
        if package.parent() != Some(parent.as_path()) {
            return Err("HUB_UPDATE_FILE_INVALID");
        }
        let bytes = read_bounded(&package, MAX_PACKAGE)?;
        update
            .verify(&bytes)
            .map_err(|_| "HUB_UPDATE_SIGNATURE_INVALID")?;
        Ok((update, bytes))
    })
    .await
    .map_err(|_| "HUB_UPDATE_FAILED")??;
    set_candidate(&state, Some(update), Some(bytes)).map(Some)
}
#[tauri::command]
/// Cierra el host bajo exclusión antes de delegar el reemplazo al instalador nativo.
///
/// # Errors
///
/// Devuelve un código estable ante selección inválida, servicio no disponible o rechazo de la operación, sin datos privados.
pub async fn install_hub_update(
    consent: bool,
    app: tauri::AppHandle,
    state: State<'_, SelfUpdate>,
    distribution: State<'_, crate::distribution::Distribution>,
    runtime: State<'_, tokio::sync::Mutex<crate::runtime::Runtime>>,
) -> Result<()> {
    if !consent {
        return Err("NO_CONSENT");
    }
    let _operation = state.operation.try_lock().map_err(|_| "HUB_UPDATE_BUSY")?;
    if !supported_bundle() {
        return Err("HUB_UPDATE_UNSUPPORTED");
    }
    let _distribution = distribution
        .claim_self_update()
        .map_err(|_| "HUB_UPDATE_BUSY")?;
    let (update, bytes) = {
        let mut candidate = state.candidate.lock().map_err(|_| "HUB_UPDATE_FAILED")?;
        let update = candidate.update.clone().ok_or("HUB_UPDATE_NOT_SELECTED")?;
        let bytes = candidate.package.take().ok_or("HUB_UPDATE_NOT_PREPARED")?;
        candidate.status.phase = "installing";
        (update, bytes)
    };
    // El lock impide que el mantenimiento abra de nuevo el sidecar durante el reemplazo.
    let mut runtime = runtime.lock().await;
    if runtime.prepare_self_update().await.is_err() {
        set_candidate(&state, Some(update), Some(bytes))?;
        return Err("HUB_UPDATE_HOST_BUSY");
    }
    let result = tauri::async_runtime::spawn_blocking(move || update.install(bytes)).await;
    if !matches!(result, Ok(Ok(()))) {
        state
            .candidate
            .lock()
            .map_err(|_| "HUB_UPDATE_FAILED")?
            .status
            .phase = "available";
        return Err("HUB_UPDATE_INSTALL_FAILED");
    }
    crate::presencia::actualizando();
    app.restart();
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn un_tar_o_appimage_extraida_no_se_tratan_como_un_paquete_instalado() {
        assert!(supported_installation(Some(BundleType::Deb), false, false));
        assert!(!supported_installation(Some(BundleType::Deb), true, false));
        assert!(supported_installation(
            Some(BundleType::AppImage),
            false,
            true
        ));
        assert!(!supported_installation(
            Some(BundleType::AppImage),
            false,
            false
        ));
        assert!(!supported_installation(None, false, false));
    }
    #[test]
    fn la_lectura_de_paquetes_rechaza_directorios_y_limita_bytes_antes_de_parsear() {
        let base = Path::new(env!("CARGO_MANIFEST_DIR"));
        assert!(matches!(
            read_bounded(base, 1024),
            Err("HUB_UPDATE_FILE_INVALID")
        ));
        assert!(matches!(
            read_bounded(&base.join("Cargo.toml"), 1),
            Err("HUB_UPDATE_TOO_LARGE")
        ));
        assert!(
            !read_bounded(&base.join("Cargo.toml"), MAX_MANIFEST)
                .unwrap()
                .is_empty()
        );
    }
    #[test]
    fn el_canal_exige_version_firmada_y_no_permite_downgrades() {
        let config: serde_json::Value =
            serde_json::from_str(include_str!("../tauri.conf.json")).unwrap();
        let config: tauri_plugin_updater::Config =
            serde_json::from_value(config["plugins"]["updater"].clone()).unwrap();
        assert!(config.require_signed_version);
        assert!(!config.allow_downgrades);
        assert_eq!(
            config.pubkey,
            include_str!("../../../../distribution/hub.pub").trim()
        );
        assert_eq!(config.endpoints[0].as_str(), ENDPOINT);
    }
    #[test]
    fn no_se_aceptan_descargas_ajenas_http_ni_credenciales_en_urls() {
        for raw in [
            "http://github.com/nb-digital-hq/nb-hub/releases/download/v0.2.0/pkg.deb",
            "https://evil.example/pkg.deb",
            "https://github.com/example-org/example-app/releases/download/v0.2.0/pkg.deb",
            "https://user@github.com/nb-digital-hq/nb-hub/releases/download/v0.2.0/pkg.deb",
            "https://github.com/nb-digital-hq/nb-hub/releases/download/v0.2.0/pkg.deb?token=secret",
        ] {
            assert!(!release_url(&raw.parse().unwrap()));
        }
        assert!(release_url(&"https://github.com/nb-digital-hq/nb-hub/releases/download/v0.2.0/NB.Hub_0.2.0_amd64.deb".parse().unwrap()));
    }
}
