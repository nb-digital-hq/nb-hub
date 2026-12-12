//! Los trabajadores preparan y verifican archivos; el host no recibe acceso de red.
use nb_distribution::{
    Artifact, Cache, CacheState, CancellationToken, Catalog, InstallationState, MetadataInfo,
    Progress,
};
use serde::Serialize;
use std::{
    path::PathBuf,
    sync::{Arc, Mutex},
};
use tauri::{Manager, State};

type Result<T> = std::result::Result<T, String>;
#[derive(Clone, Default)]
/// Estado de trabajos de distribución y exclusión frente a salida o actualización propia.
pub struct Distribution {
    job: Arc<Mutex<Option<Job>>>,
    // Las consultas del mismo escritorio esperan al verificador en curso; los
    // bloqueos del almacén siguen rechazando conflictos con otros procesos.
    store_gate: Arc<Mutex<()>>,
    cache_gate: Arc<Mutex<()>>,
}
struct Job {
    cancel: CancellationToken,
    view: JobView,
}
#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct JobView {
    kind: &'static str,
    target_app: &'static str,
    progress: Option<Progress>,
}
/// Reserva cuyo Drop libera la exclusión de una operación del escritorio.
pub(crate) struct JobGuard(Arc<Mutex<Option<Job>>>);
impl Drop for JobGuard {
    fn drop(&mut self) {
        if let Ok(mut job) = self.0.lock() {
            *job = None;
        }
    }
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
/// Oferta autenticada y compatible; no certifica una instalación existente.
pub struct Offer {
    artifact_id: String,
    version: String,
    bytes: u64,
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
/// Estado visible por app con progreso y errores asociados a su propia tarjeta.
pub struct DistributionView {
    offer: Option<Offer>,
    prepared: Option<Offer>,
    installation: Option<InstallationState>,
    package: Option<CacheState>,
    job: Option<JobView>,
    busy: bool,
    update_available: bool,
    metadata: Option<MetadataInfo>,
    metadata_supported: bool,
}

fn paths(app: &tauri::AppHandle) -> Result<(PathBuf, PathBuf, PathBuf)> {
    let data = app
        .path()
        .app_local_data_dir()
        .map_err(|_| "PACKAGE_IO_FAILED")?;
    Ok((
        data.join("installations"),
        app.path()
            .app_cache_dir()
            .map_err(|_| "PACKAGE_IO_FAILED")?
            .join("packages"),
        data.join("metadata"),
    ))
}
/// La aplicación de una orden de distribución. Por omisión, Sound: es la que
/// tenía la interfaz antes de que Books se publicara, y así sigue funcionando.
fn target(id: Option<String>) -> Result<&'static str> {
    let id = id.unwrap_or_else(|| "nb.sound".to_owned());
    nb_distribution::managed_apps()
        .into_iter()
        .find(|a| *a == id)
        .ok_or_else(|| "INSTALLATION_UNSUPPORTED".to_owned())
}
fn offer<'a>(catalog: &'a Catalog, app: &str) -> Option<&'a Artifact> {
    #[cfg(target_os = "linux")]
    {
        catalog
            .managed_artifact(app, std::env::consts::OS, std::env::consts::ARCH)
            .filter(|artifact| {
                // Publicación 1.0.0 reemitida con otros bytes: conservar evidencia histórica,
                // pero no ofrecer una descarga que ya no coincide. No se relaja identidad/hash.
                !(artifact.id() == "sound-linux-x64-tar-v1.0.0"
                    && artifact.sha256()
                        == "11960a3f1e14ff94fdf51880328476f7006780f106caf0927fe5657af606ba60")
            })
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = (catalog, app);
        None
    }
}
#[cfg(target_os = "linux")]
fn now() -> Result<u64> {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|t| t.as_secs())
        .map_err(|_| "PACKAGE_METADATA_INVALID".into())
}
fn catalog(
    root: &std::path::Path,
    metadata: &std::path::Path,
    app: &str,
) -> Result<(Catalog, Option<MetadataInfo>)> {
    #[cfg(target_os = "linux")]
    {
        let required = nb_distribution::InstallationStore::open_for(root, app)
            .and_then(|s| s.required_artifacts())
            .map_err(|e| e.to_string())?;
        nb_distribution::MetadataStore::open_for(metadata, app)
            .and_then(|s| {
                s.load(
                    now().map_err(|_| nb_distribution::Error::Metadata)?,
                    &required,
                )
            })
            .map_err(|e| e.to_string())
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = (root, metadata, app);
        Ok((Catalog::bundled().map_err(|e| e.to_string())?, None))
    }
}
fn selected_artifact(
    root: &std::path::Path,
    metadata: &std::path::Path,
    id: Option<&str>,
    app: &str,
) -> Result<Artifact> {
    let (catalog, info) = catalog(root, metadata, app)?;
    let artifact = if let Some(id) = id {
        match catalog.artifact(id) {
            Ok(a) => a.clone(),
            Err(_) => {
                #[cfg(target_os = "linux")]
                {
                    nb_distribution::MetadataStore::open_for(metadata, app)
                        .and_then(|s| s.lookup(id))
                        .map_err(|e| e.to_string())?
                }
                #[cfg(not(target_os = "linux"))]
                {
                    return Err("INSTALLATION_UNSUPPORTED".into());
                }
            }
        }
    } else {
        offer(&catalog, app)
            .ok_or_else(|| {
                if info.is_some_and(|i| !i.fresh) {
                    "PACKAGE_METADATA_EXPIRED"
                } else {
                    "INSTALLATION_UNSUPPORTED"
                }
                .to_owned()
            })?
            .clone()
    };
    if !artifact.supports_managed_installation()
        || artifact.app() != app
        || artifact.platform() != std::env::consts::OS
        || artifact.architecture() != std::env::consts::ARCH
    {
        return Err("INSTALLATION_UNSUPPORTED".into());
    }
    Ok(artifact)
}

fn offer_view(artifact: &Artifact) -> Offer {
    Offer {
        artifact_id: artifact.id().into(),
        version: artifact.version().into(),
        bytes: artifact.bytes(),
    }
}

impl Distribution {
    fn read_access(&self) -> Result<(Option<JobView>, Option<std::sync::MutexGuard<'_, ()>>)> {
        loop {
            let job = self.job.lock().map_err(|_| "PACKAGE_WORKER_FAILED")?;
            if let Some(job) = job.as_ref() {
                return Ok((Some(job.view.clone()), None));
            }
            // Seleccionar lectura y adquirir cache es atómico frente a claim.
            // Nunca esperar una descarga sosteniendo job ni store: una petición
            // de progreso debe poder adelantarse a una verificación anterior.
            match self.cache_gate.try_lock() {
                Ok(guard) => return Ok((None, Some(guard))),
                Err(std::sync::TryLockError::Poisoned(_)) => {
                    return Err("PACKAGE_WORKER_FAILED".into());
                }
                Err(std::sync::TryLockError::WouldBlock) => {}
            }
            drop(job);
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
    }

    ///
    /// # Errors
    ///
    /// Devuelve un código estable ante selección inválida, servicio no disponible o rechazo de la operación, sin datos privados.
    pub(crate) fn claim_shutdown(&self) -> Result<JobGuard> {
        self.claim("shutdown", "nb.hub").map(|(guard, _)| guard)
    }

    ///
    /// # Errors
    ///
    /// Devuelve un código estable ante selección inválida, servicio no disponible o rechazo de la operación, sin datos privados.
    pub(crate) fn claim_self_update(&self) -> Result<JobGuard> {
        self.claim("hub", "nb.hub").map(|(guard, _)| guard)
    }

    fn claim(
        &self,
        kind: &'static str,
        target_app: &'static str,
    ) -> Result<(JobGuard, CancellationToken)> {
        let mut job = self.job.lock().map_err(|_| "PACKAGE_WORKER_FAILED")?;
        if job.is_some() {
            return Err("PACKAGE_CACHE_BUSY".into());
        }
        let token = CancellationToken::new();
        *job = Some(Job {
            cancel: token.clone(),
            view: JobView {
                kind,
                target_app,
                progress: None,
            },
        });
        Ok((JobGuard(self.job.clone()), token))
    }
}

async fn worker<T: Send + 'static>(task: impl FnOnce() -> Result<T> + Send + 'static) -> Result<T> {
    tauri::async_runtime::spawn_blocking(task)
        .await
        .map_err(|_| "PACKAGE_WORKER_FAILED")?
}

#[tauri::command]
///
/// # Errors
///
/// Devuelve un código estable ante selección inválida, servicio no disponible o rechazo de la operación, sin datos privados.
pub async fn distribution_status(
    app: tauri::AppHandle,
    state: State<'_, Distribution>,
    target_app: Option<String>,
) -> Result<DistributionView> {
    let id = target(target_app)?;
    let (root, cache_root, metadata_root) = paths(&app)?;
    let shared = state.inner().clone();
    worker(move || {
        let (job, _cache) = shared.read_access()?;
        if job.is_some() {
            return Ok(DistributionView {
                offer: None,
                prepared: None,
                installation: None,
                package: None,
                job: job.filter(|j| j.target_app == id),
                busy: true,
                update_available: false,
                metadata: None,
                metadata_supported: cfg!(target_os = "linux"),
            });
        }
        let _store = shared
            .store_gate
            .lock()
            .map_err(|_| "PACKAGE_WORKER_FAILED")?;
        let (catalog, metadata) = catalog(&root, &metadata_root, id)?;
        let artifact = offer(&catalog, id);
        #[cfg(target_os = "linux")]
        let prepared = nb_distribution::PreparationStore::open_for(&cache_root, id)
            .and_then(|s| s.reference())
            .map_err(|e| e.to_string())?
            .map(|reference| -> Result<Artifact> {
                let candidate = selected_artifact(&root, &metadata_root, Some(&reference.id), id)
                    .map_err(|_| "PACKAGE_PREPARATION_INVALID".to_owned())?;
                if candidate.sha256() != reference.sha256 {
                    return Err("PACKAGE_PREPARATION_INVALID".into());
                }
                Ok(candidate)
            })
            .transpose()?;
        #[cfg(not(target_os = "linux"))]
        let prepared: Option<Artifact> = None;
        #[cfg(target_os = "linux")]
        let installation = Some(
            nb_distribution::InstallationStore::open_for(&root, id)
                .and_then(|s| s.status(&catalog))
                .map_err(|e| e.to_string())?,
        );
        #[cfg(not(target_os = "linux"))]
        let installation = None;
        let package = prepared
            .as_ref()
            .or(artifact)
            .map(|a| Cache::open(&cache_root).and_then(|c| c.status(a)))
            .transpose()
            .map_err(|e| e.to_string())?;
        let update_available = match (&installation, artifact) {
            (Some(InstallationState::Installed { version, .. }), Some(a)) => {
                a.compare_version(version) == Some(std::cmp::Ordering::Greater)
            }
            _ => false,
        };
        Ok(DistributionView {
            offer: artifact.map(offer_view),
            prepared: prepared.as_ref().map(offer_view),
            installation,
            package,
            job,
            busy: false,
            update_available,
            metadata,
            metadata_supported: cfg!(target_os = "linux"),
        })
    })
    .await
}

#[tauri::command]
///
/// # Errors
///
/// Devuelve un código estable ante selección inválida, servicio no disponible o rechazo de la operación, sin datos privados.
pub async fn check_sound_updates(
    app: tauri::AppHandle,
    state: State<'_, Distribution>,
    consent: bool,
    target_app: Option<String>,
) -> Result<()> {
    let id = target(target_app)?;
    if !consent {
        return Err("NO_CONSENT".into());
    }
    // Comprobación pedida por la persona: la próxima consulta verifica a fondo.
    #[cfg(target_os = "linux")]
    nb_distribution::olvidar_verificaciones();
    #[cfg(target_os = "linux")]
    {
        let (_, _, metadata) = paths(&app)?;
        let (guard, _) = state.claim("catalog", id)?;
        let store_gate = state.store_gate.clone();
        let handle = tokio::runtime::Handle::current();
        worker(move || {
            let _guard = guard;
            let fetched = handle
                .block_on(
                    nb_distribution::Downloader::new()
                        .map_err(|e| e.to_string())?
                        .owner_catalog(id),
                )
                .map_err(|e| e.to_string())?;
            let _store = store_gate.lock().map_err(|_| "PACKAGE_WORKER_FAILED")?;
            nb_distribution::MetadataStore::open_for(&metadata, id)
                .and_then(|s| {
                    s.accept(
                        &fetched,
                        now().map_err(|_| nb_distribution::Error::Metadata)?,
                    )
                })
                .map_err(|e| e.to_string())?;
            Ok(())
        })
        .await
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = (app, state, id);
        Err("PACKAGE_METADATA_UNSUPPORTED".into())
    }
}

#[tauri::command]
///
/// # Errors
///
/// Devuelve un código estable ante selección inválida, servicio no disponible o rechazo de la operación, sin datos privados.
pub async fn prepare_sound(
    app: tauri::AppHandle,
    state: State<'_, Distribution>,
    consent: bool,
    artifact_id: Option<String>,
    target_app: Option<String>,
) -> Result<()> {
    let id = target(target_app)?;
    if !consent {
        return Err("NO_CONSENT".into());
    }
    let (root, cache_root, metadata) = paths(&app)?;
    let (guard, token) = state.claim("prepare", id)?;
    let shared = state.inner().clone();
    let handle = tokio::runtime::Handle::current();
    worker(move || {
        let _guard = guard;
        let _cache = shared
            .cache_gate
            .lock()
            .map_err(|_| "PACKAGE_WORKER_FAILED")?;
        let artifact = {
            let _store = shared
                .store_gate
                .lock()
                .map_err(|_| "PACKAGE_WORKER_FAILED")?;
            selected_artifact(&root, &metadata, artifact_id.as_deref(), id)?
        };
        #[cfg(target_os = "linux")]
        nb_distribution::PreparationStore::open_for(&cache_root, id)
            .and_then(|s| s.remember(&artifact))
            .map_err(|e| e.to_string())?;
        let cache = Cache::open(&cache_root).map_err(|e| e.to_string())?;
        handle
            .block_on(
                nb_distribution::Downloader::new()
                    .map_err(|e| e.to_string())?
                    .prepare(&artifact, &cache, &token, |progress| {
                        if let Ok(mut job) = shared.job.lock()
                            && let Some(job) = job.as_mut()
                        {
                            job.view.progress = Some(progress);
                        }
                    }),
            )
            .map_err(|e| e.to_string())?;
        Ok(())
    })
    .await
}
#[tauri::command]
///
/// # Errors
///
/// Devuelve un código estable ante selección inválida, servicio no disponible o rechazo de la operación, sin datos privados.
pub async fn pause_sound(
    state: State<'_, Distribution>,
    target_app: Option<String>,
) -> Result<bool> {
    let requested = target_app.map(|id| target(Some(id))).transpose()?;
    let job = state.job.lock().map_err(|_| "PACKAGE_WORKER_FAILED")?;
    if let Some(job) = job.as_ref().filter(|job| {
        job.view.kind == "prepare" && requested.is_none_or(|id| job.view.target_app == id)
    }) {
        job.cancel.cancel();
        Ok(true)
    } else {
        Ok(false)
    }
}
#[tauri::command]
///
/// # Errors
///
/// Devuelve un código estable ante selección inválida, servicio no disponible o rechazo de la operación, sin datos privados.
pub async fn discard_sound_package(
    app: tauri::AppHandle,
    state: State<'_, Distribution>,
    consent: bool,
    artifact_id: Option<String>,
    target_app: Option<String>,
) -> Result<()> {
    let id = target(target_app)?;
    if !consent {
        return Err("NO_CONSENT".into());
    }
    let (root, cache_root, metadata) = paths(&app)?;
    let (guard, _) = state.claim("discard", id)?;
    let shared = state.inner().clone();
    worker(move || {
        let _guard = guard;
        let _cache = shared
            .cache_gate
            .lock()
            .map_err(|_| "PACKAGE_WORKER_FAILED")?;
        let artifact = {
            let _store = shared
                .store_gate
                .lock()
                .map_err(|_| "PACKAGE_WORKER_FAILED")?;
            selected_artifact(&root, &metadata, artifact_id.as_deref(), id)?
        };
        Cache::open(&cache_root)
            .and_then(|c| c.discard(&artifact))
            .map_err(|e| e.to_string())?;
        #[cfg(target_os = "linux")]
        nb_distribution::PreparationStore::open_for(&cache_root, id)
            .and_then(|s| s.clear_if(&artifact))
            .map_err(|e| e.to_string())?;
        Ok(())
    })
    .await
}
#[tauri::command]
///
/// # Errors
///
/// Devuelve un código estable ante selección inválida, servicio no disponible o rechazo de la operación, sin datos privados.
pub async fn reset_sound_preparation(
    app: tauri::AppHandle,
    state: State<'_, Distribution>,
    consent: bool,
    target_app: Option<String>,
) -> Result<()> {
    let id = target(target_app)?;
    if !consent {
        return Err("NO_CONSENT".into());
    }
    #[cfg(target_os = "linux")]
    {
        let (_, cache, _) = paths(&app)?;
        let (guard, _) = state.claim("discard", id)?;
        let gate = state.cache_gate.clone();
        worker(move || {
            let _guard = guard;
            let _cache = gate.lock().map_err(|_| "PACKAGE_WORKER_FAILED")?;
            nb_distribution::PreparationStore::open_for(&cache, id)
                .and_then(|s| s.reset())
                .map_err(|e| e.to_string())
        })
        .await
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = (app, state, id);
        Err("INSTALLATION_UNSUPPORTED".into())
    }
}

#[tauri::command]
///
/// # Errors
///
/// Devuelve un código estable ante selección inválida, servicio no disponible o rechazo de la operación, sin datos privados.
pub async fn install_sound(
    app: tauri::AppHandle,
    state: State<'_, Distribution>,
    consent: bool,
    artifact_id: Option<String>,
    target_app: Option<String>,
) -> Result<()> {
    let id = target(target_app)?;
    if !consent {
        return Err("NO_CONSENT".into());
    }
    let (root, cache_root, metadata) = paths(&app)?;
    let (guard, _) = state.claim("install", id)?;
    let shared = state.inner().clone();
    let executable = worker(move || {
        let _guard = guard;
        let _cache = shared
            .cache_gate
            .lock()
            .map_err(|_| "PACKAGE_WORKER_FAILED")?;
        let _store = shared
            .store_gate
            .lock()
            .map_err(|_| "PACKAGE_WORKER_FAILED")?;
        #[cfg(target_os = "linux")]
        {
            let mut catalog = catalog(&root, &metadata, id)?.0;
            let artifact = selected_artifact(&root, &metadata, artifact_id.as_deref(), id)?;
            if !catalog.artifacts.iter().any(|a| a.id() == artifact.id()) {
                catalog.artifacts.push(artifact.clone());
            }
            let store = nb_distribution::InstallationStore::open_for(&root, id)
                .map_err(|e| e.to_string())?;
            let cache = Cache::open(&cache_root).map_err(|e| e.to_string())?;
            store
                .install(&catalog, &artifact, &cache)
                .map_err(|e| e.to_string())?;
            nb_distribution::PreparationStore::open_for(&cache_root, id)
                .and_then(|s| s.clear_if(&artifact))
                .map_err(|e| e.to_string())?;
            store
                .executable(&catalog)
                .map_err(|e| e.to_string())?
                .ok_or("INSTALLATION_RECORD_INVALID".into())
        }
        #[cfg(not(target_os = "linux"))]
        {
            let _ = (root, cache_root, metadata, artifact_id);
            Err("INSTALLATION_UNSUPPORTED".into())
        }
    })
    .await?;
    super::runtime::select_managed(&app, id, executable)
        .await
        .map_err(|_| "PACKAGE_IO_FAILED".into())
}
#[tauri::command]
///
/// # Errors
///
/// Devuelve un código estable ante selección inválida, servicio no disponible o rechazo de la operación, sin datos privados.
pub async fn uninstall_sound(
    app: tauri::AppHandle,
    state: State<'_, Distribution>,
    consent: bool,
    target_app: Option<String>,
) -> Result<()> {
    let id = target(target_app)?;
    if !consent {
        return Err("NO_CONSENT".into());
    }
    let (root, _, metadata) = paths(&app)?;
    let (guard, _) = state.claim("uninstall", id)?;
    let store_gate = state.store_gate.clone();
    worker(move || {
        let _guard = guard;
        let _store = store_gate.lock().map_err(|_| "PACKAGE_WORKER_FAILED")?;
        #[cfg(target_os = "linux")]
        {
            let catalog = catalog(&root, &metadata, id)?.0;
            nb_distribution::InstallationStore::open_for(&root, id)
                .and_then(|s| s.uninstall(&catalog))
                .map_err(|e| e.to_string())?;
            Ok(())
        }
        #[cfg(not(target_os = "linux"))]
        {
            let _ = (root, metadata);
            Err("INSTALLATION_UNSUPPORTED".into())
        }
    })
    .await
}
///
/// # Errors
///
/// Devuelve un código estable ante selección inválida, servicio no disponible o rechazo de la operación, sin datos privados.
pub async fn managed_executable(
    app: &tauri::AppHandle,
    id: &'static str,
) -> Result<Option<PathBuf>> {
    managed_path(app, id, true).await
}
///
/// # Errors
///
/// Devuelve un código estable ante selección inválida, servicio no disponible o rechazo de la operación, sin datos privados.
pub async fn managed_presence(app: &tauri::AppHandle, id: &'static str) -> Result<Option<PathBuf>> {
    managed_path(app, id, false).await
}
async fn managed_path(
    app: &tauri::AppHandle,
    id: &'static str,
    verified: bool,
) -> Result<Option<PathBuf>> {
    #[cfg(target_os = "linux")]
    {
        let (root, _, metadata) = paths(app)?;
        let store_gate = app.state::<Distribution>().store_gate.clone();
        worker(move || {
            let _store = store_gate.lock().map_err(|_| "PACKAGE_WORKER_FAILED")?;
            let catalog = catalog(&root, &metadata, id)?.0;
            nb_distribution::InstallationStore::open_for(&root, id)
                .and_then(|s| {
                    if verified {
                        s.executable(&catalog)
                    } else {
                        s.registered_executable(&catalog)
                    }
                })
                .map_err(|e| e.to_string())
        })
        .await
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = (app, id, verified);
        Ok(None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[cfg(target_os = "linux")]
    #[test]
    fn el_catalogo_ofrece_el_paquete_administrado_vigente_de_sound() {
        let catalog = Catalog::bundled().unwrap();
        let artifact = offer(&catalog, "nb.sound").unwrap();
        assert_eq!(artifact.id(), "sound-linux-x64-tar-v1.0.0");
    }
    use std::{sync::mpsc, thread, time::Duration};

    #[test]
    fn la_salida_no_interrumpe_trabajos_y_excluye_nuevas_instalaciones() {
        let state = Distribution::default();
        for kind in ["prepare", "install", "uninstall", "hub"] {
            let (job, _) = state.claim(kind, "nb.books").unwrap();
            assert!(state.claim_shutdown().is_err());
            drop(job);
        }
        let shutdown = state.claim_shutdown().unwrap();
        assert!(state.claim("install", "nb.books").is_err());
        assert!(state.claim_self_update().is_err());
        drop(shutdown);
        assert!(state.claim("install", "nb.books").is_ok());
    }

    #[test]
    fn el_progreso_no_espera_la_descarga_ni_la_extraccion() {
        let state = Distribution::default();
        let (job, _) = state.claim("prepare", "nb.books").unwrap();
        let cache = state.cache_gate.lock().unwrap();
        let store = state.store_gate.lock().unwrap();
        let shared = state.clone();
        let (send, receive) = mpsc::channel();
        let worker = thread::spawn(move || {
            let (view, guard) = shared.read_access().unwrap();
            send.send((view.map(|v| v.kind), guard.is_some())).unwrap();
        });
        let result = receive.recv_timeout(Duration::from_secs(2));
        drop(cache);
        drop(store);
        worker.join().unwrap();
        drop(job);
        assert_eq!(result.unwrap(), (Some("prepare"), false));
    }

    #[test]
    fn una_consulta_pendiente_observa_el_trabajo_sin_esperar_su_cache() {
        let state = Distribution::default();
        let cache = state.cache_gate.lock().unwrap();
        let shared = state.clone();
        let (started, ready) = mpsc::channel();
        let (send, receive) = mpsc::channel();
        let worker = thread::spawn(move || {
            started.send(()).unwrap();
            let (view, guard) = shared.read_access().unwrap();
            send.send((view.map(|v| v.kind), guard.is_some())).unwrap();
        });
        ready.recv_timeout(Duration::from_secs(2)).unwrap();
        let (job, _) = state.claim("prepare", "nb.books").unwrap();
        let result = receive.recv_timeout(Duration::from_secs(2));
        drop(cache);
        worker.join().unwrap();
        drop(job);
        assert_eq!(result.unwrap(), (Some("prepare"), false));
    }
}
