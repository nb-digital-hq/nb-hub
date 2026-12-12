//! Puente del escritorio Tauri sobre el supervisor residente; la UI no es dueña de los datos propietarios.

use crate::discovery::{self, Discovery, Source};
use nb_capability::port::{Bootstrap, Client as OwnerClient, Control};
#[cfg(any(target_os = "linux", windows))]
use nb_protocol::attachment::{AttachmentFailure, AttachmentSpec, PrivatePath};
use nb_protocol::{
    Operation, ResultData,
    attachment::{AttachmentDenial, AttachmentState},
    capability::{ChangeResult, Epoch, ResourceKey, Revision, Snapshot},
    frame::write_frame,
    host::{AdminOperation, AdminOutcome, Credential, Permission},
    local,
};
use nb_service::supervisor::Supervisor;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
    process::Stdio,
    time::{Duration, Instant},
};
use tauri::{Manager, State};
use tauri_plugin_dialog::DialogExt;
use tokio::{
    process::{Child, ChildStdin, Command},
    sync::Mutex,
    time::{sleep, timeout},
};

/// Estado compartido del runtime tal como lo reciben los comandos.
pub(crate) type Shared<'a> = State<'a, Mutex<Runtime>>;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
/// Fallos del puente expresados mediante códigos sin rutas ni contenido privado.
pub enum AppError {
    Unavailable,
    InvalidApp,
    InvalidInput,
    StartFailed,
    AlreadyRunning,
    LinkFailed,
    HostFailed,
    StorageFailed,
    NoConsent,
    #[cfg_attr(not(target_os = "linux"), allow(dead_code))]
    AuthorizationRejected,
    #[cfg_attr(not(target_os = "linux"), allow(dead_code))]
    AuthorizationRevoked,
    #[cfg_attr(not(target_os = "linux"), allow(dead_code))]
    AuthorizationExpired,
    #[cfg_attr(not(target_os = "linux"), allow(dead_code))]
    IdentityUnavailable,
    #[cfg_attr(not(target_os = "linux"), allow(dead_code))]
    Cancelled,
    InventoryChanged,
}
type AppResult<T> = Result<T, AppError>;
#[derive(Default)]
struct AppLinkState {
    provider: Option<Provider>,
    pending_attachment: Option<Epoch>,
    remembered: bool,
    revoked: bool,
    #[cfg_attr(not(target_os = "linux"), allow(dead_code))]
    last_auto_attach: Option<Instant>,
}
#[derive(Default)]
/// Supervisor residente y vínculos de apps; su vida no depende de una ventana abierta.
pub struct Runtime {
    host: Option<Supervisor>,
    links: BTreeMap<String, AppLinkState>,
    paths: BTreeMap<String, PathBuf>,
    loaded: bool,
    stopped: bool,
    mesh_configured: bool,
    infrastructure_configured: bool,
}
impl Runtime {
    fn link(&self, id: &str) -> Option<&AppLinkState> {
        self.links.get(id)
    }
    fn link_mut(&mut self, id: &str) -> &mut AppLinkState {
        self.links.entry(id.to_owned()).or_default()
    }
}
struct Provider {
    child: Option<Child>,
    control: Option<ChildStdin>,
    attachment: Option<Epoch>,
    key: ResourceKey,
    grant: u64,
    credential: Credential,
    renew_at: Instant,
    renewable: bool,
}
enum StartedOwner {
    Legacy(Snapshot<Value>, bool),
    #[cfg(any(target_os = "linux", windows))]
    Attachment(local::rendezvous::Advertisement),
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
/// Presencia y selección confirmadas de una app, independientes de su autorización.
pub struct AppInfo {
    id: &'static str,
    installed: bool,
    linked: bool,
    detected: bool,
    source: Option<Source>,
    candidate_count: usize,
    selection_missing: bool,
    version: Option<String>,
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
/// Estado agregado del Hub calculado desde descubrimiento y host reales.
pub struct Overview {
    apps: Vec<AppInfo>,
    host_ready: bool,
    sound_connected: bool,
    sound_authorized: bool,
    sound_revoked: bool,
    books_connected: bool,
    books_authorized: bool,
    books_revoked: bool,
    selfcare_connected: bool,
    selfcare_authorized: bool,
    selfcare_revoked: bool,
    platform: &'static str,
    discovery: DiscoveryStatus,
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
/// Disponibilidad y revisión de la vigilancia, sin suponer cobertura total del disco.
pub struct DiscoveryStatus {
    ready: bool,
    watching: bool,
    limited: bool,
    revision: u64,
}

fn is_executable(path: &Path) -> bool {
    discovery::is_executable(path)
}
fn candidates(id: &str) -> AppResult<Vec<PathBuf>> {
    if !discovery::supported(id) {
        return Err(AppError::InvalidApp);
    }
    Ok(discovery::Plan::system()
        .fixed
        .into_iter()
        .filter(|c| c.id == id)
        .map(|c| c.path)
        .collect())
}
fn config_path(app: &tauri::AppHandle) -> AppResult<PathBuf> {
    Ok(app
        .path()
        .app_config_dir()
        .map_err(|_| AppError::StorageFailed)?
        .join("applications.json"))
}
fn sound_link_path(app: &tauri::AppHandle) -> AppResult<PathBuf> {
    Ok(app
        .path()
        .app_config_dir()
        .map_err(|_| AppError::StorageFailed)?
        .join("sound-link.json"))
}
fn app_links_path(app: &tauri::AppHandle) -> AppResult<PathBuf> {
    Ok(app
        .path()
        .app_config_dir()
        .map_err(|_| AppError::StorageFailed)?
        .join("app-links.json"))
}
#[derive(Serialize, Deserialize)]
struct SoundLinkRecord {
    remembered: bool,
}
fn read_sound_link_file(path: &Path) -> bool {
    std::fs::read(path)
        .ok()
        .and_then(|bytes| serde_json::from_slice::<SoundLinkRecord>(&bytes).ok())
        .is_some_and(|record| record.remembered)
}
fn write_sound_link_file(path: &Path, remembered: bool) -> AppResult<()> {
    write_private_json(path, &SoundLinkRecord { remembered })
}
fn write_private_json<T: Serialize>(path: &Path, value: &T) -> AppResult<()> {
    std::fs::create_dir_all(path.parent().ok_or(AppError::StorageFailed)?)
        .map_err(|_| AppError::StorageFailed)?;
    let staging = path.with_extension("json.tmp");
    let data = serde_json::to_vec(value).map_err(|_| AppError::StorageFailed)?;
    let result = (|| -> AppResult<()> {
        use std::io::Write;
        let mut options = std::fs::OpenOptions::new();
        options.write(true).create(true).truncate(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        let mut file = options
            .open(&staging)
            .map_err(|_| AppError::StorageFailed)?;
        file.write_all(&data).map_err(|_| AppError::StorageFailed)?;
        file.sync_all().map_err(|_| AppError::StorageFailed)?;
        std::fs::rename(&staging, path).map_err(|_| AppError::StorageFailed)?;
        Ok(())
    })();
    if result.is_err() {
        let _ = std::fs::remove_file(&staging);
    }
    result
}
fn save_app_links(app: &tauri::AppHandle, links: &BTreeMap<String, AppLinkState>) -> AppResult<()> {
    let map: BTreeMap<&str, bool> = links
        .iter()
        .map(|(k, v)| (k.as_str(), v.remembered))
        .collect();
    if let Ok(legacy) = sound_link_path(app) {
        let _ = write_sound_link_file(&legacy, links.get("nb.sound").is_some_and(|s| s.remembered));
    }
    let path = app_links_path(app)?;
    write_private_json(&path, &map)
}
impl Runtime {
    /// Consulta autenticada mínima; no registra proveedores ni concede acceso de dominio.
    pub(crate) async fn service_health(&mut self, app: &tauri::AppHandle) -> bool {
        self.load(app);
        for id in ["nb.sound", "nb.books", "nb.selfcare"] {
            let _ = self.maintain_app(id).await;
        }
        self.probe_host().await.is_ok()
    }

    async fn probe_host(&mut self) -> AppResult<()> {
        let host = self.host().await?;
        let (grant, credential) = host
            .grant(vec![Permission::Ping])
            .await
            .map_err(|_| AppError::HostFailed)?;
        let result = async {
            let mut client = host
                .connect(credential)
                .await
                .map_err(|_| AppError::HostFailed)?;
            match timeout(Duration::from_secs(5), client.call(Operation::Ping)).await {
                Ok(Ok(ResultData::Pong)) => Ok(()),
                _ => Err(AppError::HostFailed),
            }
        }
        .await;
        let revoked = matches!(
            host.call(AdminOperation::Revoke { grant_id: grant }).await,
            Ok(AdminOutcome::Revoked)
        );
        if result.is_err() || !revoked {
            self.host = None;
            for link in self.links.values_mut() {
                link.provider = None;
            }
            return Err(AppError::HostFailed);
        }
        Ok(())
    }

    ///
    /// # Errors
    ///
    /// Devuelve un código estable ante selección inválida, servicio no disponible o rechazo de la operación, sin datos privados.
    pub(crate) async fn shutdown(&mut self) -> AppResult<()> {
        self.prepare_self_update().await?;
        self.stopped = true;
        Ok(())
    }

    ///
    /// # Errors
    ///
    /// Devuelve un código estable ante selección inválida, servicio no disponible o rechazo de la operación, sin datos privados.
    pub(crate) async fn prepare_self_update(&mut self) -> AppResult<()> {
        if self
            .links
            .values()
            .any(|link| link.pending_attachment.is_some())
        {
            return Err(AppError::AlreadyRunning);
        }
        let ids: Vec<String> = self.links.keys().cloned().collect();
        for id in ids {
            self.release_provider(&id).await;
        }
        if let Some(mut host) = self.host.take() {
            let _ = host.call(AdminOperation::Shutdown).await;
            let deadline = Instant::now() + Duration::from_secs(5);
            while host.is_running() {
                if Instant::now() >= deadline {
                    return Err(AppError::HostFailed);
                }
                tokio::time::sleep(Duration::from_millis(50)).await;
            }
        }
        Ok(())
    }

    async fn release_provider(&mut self, id: &str) {
        let provider = self.links.get_mut(id).and_then(|link| link.provider.take());
        if let Some(provider) = provider
            && let Some(host) = self.host.as_mut()
        {
            let revoked = matches!(
                host.call(AdminOperation::Revoke {
                    grant_id: provider.grant
                })
                .await,
                Ok(AdminOutcome::Revoked)
            );
            let unregistered = matches!(
                host.call(AdminOperation::UnregisterOwner { key: provider.key })
                    .await,
                Ok(AdminOutcome::Unregistered)
            );
            // Un canal incierto no conserva un host con permisos residuales.
            if !revoked || !unregistered {
                self.host = None;
            }
        }
    }

    async fn maintain_app(&mut self, id: &str) -> AppResult<()> {
        if let Some(att_id) = self
            .link(id)
            .and_then(|link| link.provider.as_ref())
            .and_then(|provider| provider.attachment.clone())
        {
            let report = match self.host.as_mut() {
                Some(host) => host
                    .call(AdminOperation::AttachmentStatus { id: att_id })
                    .await
                    .ok(),
                None => None,
            };
            if !matches!(&report, Some(AdminOutcome::AttachmentReport(report))
                if matches!(&report.result, AttachmentState::Connected { key }
                    if self.link(id).and_then(|l| l.provider.as_ref()).is_some_and(|p| &p.key == key)))
            {
                if matches!(
                    &report,
                    Some(AdminOutcome::AttachmentReport(report))
                        if matches!(
                            report.result,
                            AttachmentState::Denied {
                                reason: AttachmentDenial::Revoked | AttachmentDenial::Rejected
                            }
                        )
                ) {
                    let link = self.link_mut(id);
                    link.remembered = false;
                    link.revoked = matches!(
                        &report,
                        Some(AdminOutcome::AttachmentReport(report))
                            if matches!(
                                report.result,
                                AttachmentState::Denied {
                                    reason: AttachmentDenial::Revoked
                                }
                            )
                    );
                }
                self.release_provider(id).await;
                return Err(AppError::Unavailable);
            }
        }
        let child_exited = self
            .links
            .get_mut(id)
            .and_then(|link| link.provider.as_mut())
            .and_then(|provider| provider.child.as_mut())
            .is_some_and(|child| !matches!(child.try_wait(), Ok(None)));
        if child_exited {
            self.release_provider(id).await;
            return Err(AppError::Unavailable);
        }
        let Some((renew_at, renewable, grant)) = self
            .link(id)
            .and_then(|link| link.provider.as_ref())
            .map(|p| (p.renew_at, p.renewable, p.grant))
        else {
            return Ok(());
        };
        if Instant::now() < renew_at {
            return Ok(());
        }
        if !renewable {
            self.release_provider(id).await;
            return Err(AppError::Unavailable);
        }
        let renewed = match self.host.as_mut() {
            Some(host) => host.renew(grant).await.ok(),
            None => None,
        };
        match renewed {
            Some(lifetime) => {
                let wrote = if let Some(control) = self
                    .links
                    .get_mut(id)
                    .and_then(|link| link.provider.as_mut())
                    .and_then(|provider| provider.control.as_mut())
                {
                    matches!(
                        timeout(
                            Duration::from_secs(5),
                            write_frame(control, &Control::Renew)
                        )
                        .await,
                        Ok(Ok(()))
                    )
                } else {
                    true
                };
                if !wrote {
                    self.release_provider(id).await;
                    return Err(AppError::LinkFailed);
                }
                let Some((key, credential)) = self
                    .link(id)
                    .and_then(|link| link.provider.as_ref())
                    .map(|p| (p.key.clone(), p.credential.clone()))
                else {
                    return Err(AppError::Unavailable);
                };
                let confirmed = async {
                    let host = self.host.as_ref().ok_or(AppError::HostFailed)?;
                    let mut client = host
                        .connect(credential)
                        .await
                        .map_err(|_| AppError::HostFailed)?;
                    match client
                        .call(Operation::ReadResource { key })
                        .await
                        .map_err(|_| AppError::LinkFailed)?
                    {
                        ResultData::ResourceSnapshot(snapshot) => frequency(snapshot).map(|_| ()),
                        _ => Err(AppError::LinkFailed),
                    }
                };
                if !matches!(
                    timeout(Duration::from_secs(10), confirmed).await,
                    Ok(Ok(()))
                ) {
                    self.release_provider(id).await;
                    return Err(AppError::LinkFailed);
                }
                if let Some(provider) = self
                    .links
                    .get_mut(id)
                    .and_then(|link| link.provider.as_mut())
                {
                    provider.renew_at = Instant::now() + lifetime / 2;
                }
                Ok(())
            }
            None => {
                self.release_provider(id).await;
                Err(AppError::HostFailed)
            }
        }
    }

    fn load(&mut self, app: &tauri::AppHandle) {
        if self.loaded {
            return;
        }
        self.loaded = true;
        if let Ok(path) = config_path(app)
            && let Ok(bytes) = std::fs::read(path)
            && let Ok(paths) = serde_json::from_slice::<BTreeMap<String, PathBuf>>(&bytes)
        {
            self.paths = paths
                .into_iter()
                .filter(|(id, _)| candidates(id).is_ok())
                .collect();
        }
        if let Ok(links_path) = app_links_path(app)
            && let Ok(bytes) = std::fs::read(&links_path)
            && let Ok(remembered_map) = serde_json::from_slice::<BTreeMap<String, bool>>(&bytes)
        {
            for (id, remembered) in remembered_map {
                if remembered {
                    self.link_mut(&id).remembered = true;
                }
            }
        } else if let Ok(link_path) = sound_link_path(app)
            && read_sound_link_file(&link_path)
        {
            self.link_mut("nb.sound").remembered = true;
        }
        app.state::<Discovery>()
            .watch_selected(self.paths.values().cloned().collect());
    }
    async fn resolve(&self, id: &str, app: &tauri::AppHandle) -> AppResult<PathBuf> {
        let managed_root = app
            .path()
            .app_local_data_dir()
            .map_err(|_| AppError::StorageFailed)?
            .join("installations");
        let managed_root = managed_root.canonicalize().unwrap_or(managed_root);
        let gestionada = nb_distribution::managed_apps()
            .into_iter()
            .find(|a| *a == id);
        let selected_managed = gestionada.is_some()
            && self
                .paths
                .get(id)
                .is_some_and(|p| p.starts_with(&managed_root));
        if let Some(path) = self.paths.get(id)
            && (gestionada.is_none() || !path.starts_with(&managed_root))
        {
            if !is_executable(path) {
                return Err(AppError::Unavailable);
            }
            return path.canonicalize().map_err(|_| AppError::Unavailable);
        }
        if let Some(gestionada) = gestionada {
            let managed = super::distribution::managed_executable(app, gestionada)
                .await
                .map_err(|_| AppError::StorageFailed)?;
            if let Some(path) = managed {
                return Ok(path);
            }
            if selected_managed {
                return Err(AppError::Unavailable);
            }
        }
        app.state::<Discovery>()
            .snapshot()
            .candidates
            .get(id)
            .and_then(|paths| paths.first())
            .filter(|candidate| is_executable(&candidate.path))
            .map(|candidate| candidate.path.clone())
            .ok_or(AppError::Unavailable)
    }

    async fn host(&mut self) -> AppResult<&mut Supervisor> {
        if self.stopped {
            return Err(AppError::HostFailed);
        }
        if self.host.as_mut().is_some_and(|host| !host.is_running()) {
            self.host = None;
            for link in self.links.values_mut() {
                link.provider = None;
            }
        }
        if self.host.is_none() {
            self.mesh_configured = false;
            self.infrastructure_configured = false;
            let path = std::env::current_exe()
                .map_err(|_| AppError::HostFailed)?
                .with_file_name(format!("nb-service{}", std::env::consts::EXE_SUFFIX));
            self.host = Some(
                Supervisor::start(&path)
                    .await
                    .map_err(|_| AppError::HostFailed)?,
            );
        }
        self.host.as_mut().ok_or(AppError::HostFailed)
    }
    async fn client_for(&mut self, id: &str) -> AppResult<nb_service::host::LocalClient> {
        self.maintain_app(id).await?;
        let credential = self
            .link(id)
            .and_then(|link| link.provider.as_ref())
            .ok_or(AppError::Unavailable)?
            .credential
            .clone();
        self.host()
            .await?
            .connect(credential)
            .await
            .map_err(|_| AppError::HostFailed)
    }
}

#[tauri::command]
/// Indica si esta compilación admite herramientas explícitas de loopback de desarrollo.
pub fn infrastructure_development() -> bool {
    cfg!(debug_assertions)
}

#[tauri::command]
///
/// # Errors
///
/// Devuelve un código estable ante selección inválida, servicio no disponible o rechazo de la operación, sin datos privados.
pub async fn infrastructure_pick(
    app: tauri::AppHandle,
    kind: String,
) -> Result<Option<String>, &'static str> {
    let (sender, receiver) = tokio::sync::oneshot::channel();
    let builder = app.dialog().file();
    match kind.as_str() {
        "save_backup" => builder
            .add_filter("NB Backup", &["nbbackup"])
            .set_file_name(crate::resident::texto(
                "respaldo.nbbackup",
                "backup.nbbackup",
                "copia.nbbackup",
            ))
            .save_file(move |f| {
                let _ = sender.send(f);
            }),
        "save_export" => builder
            .set_file_name(crate::resident::texto(
                "exportacion-restaurada.bin",
                "restored-export.bin",
                "exportacao-restaurada.bin",
            ))
            .save_file(move |f| {
                let _ = sender.send(f);
            }),
        "catalog" => builder
            .add_filter(
                crate::resident::texto("Catálogo firmado", "Signed catalog", "Catálogo assinado"),
                &["json"],
            )
            .pick_file(move |f| {
                let _ = sender.send(f);
            }),
        "source" | "backup" => builder.pick_file(move |f| {
            let _ = sender.send(f);
        }),
        _ => return Err("INFRA_INVALID_INPUT"),
    }
    receiver
        .await
        .map_err(|_| "INFRA_DIALOG_FAILED")?
        .map(|f| {
            f.into_path()
                .map(|p| p.to_string_lossy().into_owned())
                .map_err(|_| "INFRA_INVALID_INPUT")
        })
        .transpose()
}
#[derive(serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
/// Sobre de importación con cuerpo exacto, firma y clave editorial que deberá consentirse.
pub struct SignedModelCatalog {
    body: String,
    signature: String,
    publisher: String,
}
#[tauri::command]
///
/// # Errors
///
/// Devuelve un código estable ante selección inválida, servicio no disponible o rechazo de la operación, sin datos privados.
pub async fn infrastructure_catalog(
    path: nb_protocol::attachment::PrivatePath,
) -> Result<SignedModelCatalog, &'static str> {
    use std::io::Read;
    if !std::fs::symlink_metadata(path.as_path())
        .map_err(|_| "MODEL_CATALOG_INVALID")?
        .is_file()
    {
        return Err("MODEL_CATALOG_INVALID");
    }
    let f = std::fs::File::open(path.as_path()).map_err(|_| "MODEL_CATALOG_INVALID")?;
    if !f.metadata().map_err(|_| "MODEL_CATALOG_INVALID")?.is_file() {
        return Err("MODEL_CATALOG_INVALID");
    }
    let mut bytes = Vec::new();
    f.take(48001)
        .read_to_end(&mut bytes)
        .map_err(|_| "MODEL_CATALOG_INVALID")?;
    if bytes.len() > 48000 {
        return Err("MODEL_CATALOG_INVALID");
    }
    serde_json::from_slice(&bytes).map_err(|_| "MODEL_CATALOG_INVALID")
}

#[tauri::command]
///
/// # Errors
///
/// Devuelve un código estable ante selección inválida, servicio no disponible o rechazo de la operación, sin datos privados.
pub async fn infrastructure_command(
    app: tauri::AppHandle,
    state: Shared<'_>,
    command: nb_protocol::infrastructure::Command,
) -> Result<nb_protocol::infrastructure::Reply, &'static str> {
    let mut runtime = state.lock().await;
    runtime.host().await.map_err(|_| "INFRA_HOST_FAILED")?;
    if !runtime.infrastructure_configured {
        let directory = app
            .path()
            .app_data_dir()
            .map_err(|_| "INFRA_STORAGE_FAILED")?
            .join("infrastructure");
        if !matches!(
            runtime
                .host()
                .await
                .map_err(|_| "INFRA_HOST_FAILED")?
                .call(AdminOperation::ConfigureInfrastructure {
                    directory: nb_protocol::attachment::PrivatePath::new(directory)
                })
                .await,
            Ok(AdminOutcome::InfrastructureConfigured)
        ) {
            return Err("INFRA_CONFIGURE_FAILED");
        }
        runtime.infrastructure_configured = true;
    }
    match runtime
        .host()
        .await
        .map_err(|_| "INFRA_HOST_FAILED")?
        .call(AdminOperation::Infrastructure { command })
        .await
        .map_err(|_| "INFRA_HOST_FAILED")?
    {
        AdminOutcome::Infrastructure(reply) => Ok(reply),
        _ => Err("INFRA_PROTOCOL_ERROR"),
    }
}

#[tauri::command]
///
/// # Errors
///
/// Devuelve un código estable ante selección inválida, servicio no disponible o rechazo de la operación, sin datos privados.
pub async fn mesh_command(
    app: tauri::AppHandle,
    state: Shared<'_>,
    command: nb_protocol::mesh::MeshCommand,
) -> Result<nb_protocol::mesh::MeshReply, &'static str> {
    let mut runtime = state.lock().await;
    runtime.host().await.map_err(|_| "MESH_HOST_FAILED")?;
    if !runtime.mesh_configured {
        let directory = app
            .path()
            .app_data_dir()
            .map_err(|_| "MESH_STORAGE_FAILED")?
            .join("mesh");
        let host = runtime.host().await.map_err(|_| "MESH_HOST_FAILED")?;
        if !matches!(
            host.call(AdminOperation::ConfigureMesh {
                directory: nb_protocol::attachment::PrivatePath::new(directory)
            })
            .await,
            Ok(AdminOutcome::MeshConfigured)
        ) {
            return Err("MESH_CONFIGURE_FAILED");
        }
        runtime.mesh_configured = true;
    }
    let recordar = match &command {
        nb_protocol::mesh::MeshCommand::Start {
            ephemeral: false, ..
        }
        | nb_protocol::mesh::MeshCommand::Stop => Some(command.clone()),
        _ => None,
    };
    let reply = match runtime
        .host()
        .await
        .map_err(|_| "MESH_HOST_FAILED")?
        .call(AdminOperation::Mesh { command })
        .await
        .map_err(|_| "MESH_HOST_FAILED")?
    {
        AdminOutcome::Mesh(reply) => reply,
        _ => return Err("MESH_PROTOCOL_ERROR"),
    };
    if let (Some(orden), Ok(dir)) = (recordar, app.path().app_data_dir()) {
        recordar_arranque_mesh(&dir, &orden);
    }
    Ok(reply)
}

const ARRANQUE_MESH: &str = "mesh-arranque.json";

/// Un arranque permanente de NB Mesh se recuerda para reanudarlo con el Hub;
/// apagarlo a mano lo olvida.
fn recordar_arranque_mesh(dir: &std::path::Path, orden: &nb_protocol::mesh::MeshCommand) {
    let ruta = dir.join(ARRANQUE_MESH);
    match orden {
        nb_protocol::mesh::MeshCommand::Start { .. } => {
            if let Ok(json) = serde_json::to_vec(orden) {
                let _ = std::fs::create_dir_all(dir);
                let _ = std::fs::write(ruta, json);
            }
        }
        _ => {
            let _ = std::fs::remove_file(ruta);
        }
    }
}

/// La dirección recordada si sigue existiendo; si no, la primera de la red local.
fn direccion_vigente(guardada: &str, disponibles: &[String]) -> Option<String> {
    if disponibles.iter().any(|d| d == guardada) {
        return Some(guardada.to_owned());
    }
    disponibles
        .iter()
        .find(|d| d.as_str() != "127.0.0.1")
        .or_else(|| disponibles.first())
        .cloned()
}

/// Reanuda NB Mesh como estaba al cerrar el Hub, con o sin ventana: así los
/// teléfonos vinculados reconectan solos.
pub async fn reanudar_mesh(app: tauri::AppHandle) {
    let Ok(dir) = app.path().app_data_dir() else {
        return;
    };
    let Some(nb_protocol::mesh::MeshCommand::Start {
        listen_ip,
        port,
        label,
        discovery,
        ephemeral,
    }) = std::fs::read(dir.join(ARRANQUE_MESH))
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok())
    else {
        return;
    };
    let estado = app.state::<Mutex<Runtime>>();
    let Ok(nb_protocol::mesh::MeshReply::Status(actual)) = mesh_command(
        app.clone(),
        estado.clone(),
        nb_protocol::mesh::MeshCommand::Status,
    )
    .await
    else {
        return;
    };
    if actual.active {
        return;
    }
    let Some(listen_ip) = direccion_vigente(&listen_ip, &actual.interfaces) else {
        return;
    };
    let _ = mesh_command(
        app.clone(),
        estado,
        nb_protocol::mesh::MeshCommand::Start {
            listen_ip,
            port,
            label,
            discovery,
            ephemeral,
        },
    )
    .await;
}

#[tauri::command]
///
/// # Errors
///
/// Devuelve un código estable ante selección inválida, servicio no disponible o rechazo de la operación, sin datos privados.
pub async fn overview(app: tauri::AppHandle, state: Shared<'_>) -> AppResult<Overview> {
    let mut rt = state.lock().await;
    rt.load(&app);
    let snapshot = app.state::<Discovery>().snapshot();
    let root = app
        .path()
        .app_local_data_dir()
        .map_err(|_| AppError::StorageFailed)?
        .join("installations");
    let root = root.canonicalize().unwrap_or(root);
    let mut apps = Vec::new();
    for id in ["nb.sound", "nb.books", "nb.selfcare"] {
        let selected = rt.paths.get(id);
        let selected_managed = selected.is_some_and(|p| p.starts_with(&root));
        let managed = super::distribution::managed_presence(&app, id)
            .await
            .ok()
            .flatten();
        let external = selected.filter(|p| !p.starts_with(&root));
        let linked =
            external.is_some_and(|p| is_executable(p)) || (managed.is_some() && external.is_none());
        let candidates = snapshot.candidates.get(id);
        let candidate = candidates.and_then(|c| c.first());
        let detected = candidate.is_some();
        let selection_missing =
            external.is_some_and(|p| !is_executable(p)) || (selected_managed && managed.is_none());
        apps.push(AppInfo {
            id,
            installed: linked || detected || managed.is_some(),
            linked,
            detected,
            source: if external.is_some_and(|p| is_executable(p)) {
                Some(Source::Manual)
            } else if managed.is_some() {
                Some(Source::Managed)
            } else {
                candidate.map(|c| c.source)
            },
            candidate_count: candidates.map_or(0, Vec::len),
            selection_missing,
            version: None,
        });
    }
    for id in ["nb.hub", "nb.capital", "nb.vault", "nb.memory"] {
        let own = id == "nb.hub";
        apps.push(AppInfo {
            id,
            installed: own,
            linked: own,
            detected: false,
            source: None,
            candidate_count: 0,
            selection_missing: false,
            version: own.then(|| app.package_info().version.to_string()),
        });
    }
    let _ = rt.host().await;
    for app_id in ["nb.sound", "nb.books", "nb.selfcare"] {
        let remembered = rt.link(app_id).is_some_and(|l| l.remembered);
        if let Err(AppError::Unavailable) = rt.maintain_app(app_id).await
            && !remembered
        {
            let _ = save_app_links(&app, &rt.links);
        }
        let installed = apps.iter().any(|item| item.id == app_id && item.installed);
        if !installed && rt.link(app_id).is_some_and(|l| l.remembered) {
            let link = rt.link_mut(app_id);
            link.remembered = false;
            link.revoked = false;
            let _ = save_app_links(&app, &rt.links);
        }
        #[cfg(any(target_os = "linux", windows))]
        if installed
            && rt.link(app_id).is_some_and(|l| {
                l.remembered
                    && l.provider.is_none()
                    && l.pending_attachment.is_none()
                    && l.last_auto_attach
                        .is_none_or(|last| last.elapsed() >= Duration::from_secs(3))
            })
            && let Ok(path) = rt.resolve(app_id, &app).await
            && let Ok(Some(ad)) = discover_app(app_id, &path)
        {
            rt.link_mut(app_id).last_auto_attach = Some(Instant::now());
            if let Ok(id) = begin_attachment(&mut rt, &app, &path, &ad).await {
                let expected = ad.resource().clone();
                rt.link_mut(app_id).pending_attachment = Some(id.clone());
                // El canal puede tardar (más fuera de Linux): se espera aparte y el
                // resumen vuelve ya; al terminar se avisa para refrescar la vista.
                let app = app.clone();
                tauri::async_runtime::spawn(async move {
                    let state = app.state::<Mutex<Runtime>>();
                    let state = &state;
                    // CIM y el inicio del canal pueden tardar más que la comprobación de /proc.
                    let plazo = if cfg!(windows) {
                        Duration::from_secs(12)
                    } else {
                        Duration::from_millis(1200)
                    };
                    match poll_attachment(
                        state,
                        &app,
                        app_id,
                        id,
                        expected,
                        plazo,
                        Duration::from_millis(40),
                    )
                    .await
                    {
                        Ok(()) => {}
                        Err(AppError::AuthorizationRevoked) => {
                            let mut rt = state.lock().await;
                            let link = rt.link_mut(app_id);
                            link.remembered = false;
                            link.revoked = true;
                            let _ = save_app_links(&app, &rt.links);
                        }
                        Err(AppError::AuthorizationRejected)
                        | Err(AppError::AuthorizationExpired) => {
                            let mut rt = state.lock().await;
                            let link = rt.link_mut(app_id);
                            link.remembered = false;
                            link.revoked = false;
                            let _ = save_app_links(&app, &rt.links);
                        }
                        Err(_) => {}
                    }
                    let _ = tauri::Emitter::emit(&app, "applications-changed", 0u64);
                });
            }
        }
    }
    let host_ready = rt.host.as_mut().is_some_and(|host| host.is_running());
    let link_summary = |rt: &mut Runtime, id: &str| -> (bool, bool, bool) {
        let installed = apps.iter().any(|item| item.id == id && item.installed);
        let link = rt.link_mut(id);
        let connected = link.provider.is_some();
        if connected {
            link.revoked = false;
        }
        let authorized = link.remembered && installed && !link.revoked;
        let revoked = link.revoked && installed;
        (connected, authorized, revoked)
    };
    let (sound_connected, sound_authorized, sound_revoked) = link_summary(&mut rt, "nb.sound");
    let (books_connected, books_authorized, books_revoked) = link_summary(&mut rt, "nb.books");
    let (selfcare_connected, selfcare_authorized, selfcare_revoked) =
        link_summary(&mut rt, "nb.selfcare");
    Ok(Overview {
        apps,
        host_ready,
        sound_connected,
        sound_authorized,
        sound_revoked,
        books_connected,
        books_authorized,
        books_revoked,
        selfcare_connected,
        selfcare_authorized,
        selfcare_revoked,
        platform: std::env::consts::OS,
        discovery: DiscoveryStatus {
            ready: snapshot.ready,
            watching: snapshot.watching,
            limited: snapshot.limited,
            revision: snapshot.revision,
        },
    })
}
#[tauri::command]
/// Solicita refresco acotado del inventario público de aplicaciones.
pub fn rescan_applications(app: tauri::AppHandle) {
    app.state::<Discovery>().invalidate();
}

#[tauri::command]
///
/// # Errors
///
/// Devuelve un código estable ante selección inválida, servicio no disponible o rechazo de la operación, sin datos privados.
pub async fn use_detected_app(
    app: tauri::AppHandle,
    state: Shared<'_>,
    id: String,
    revision: u64,
) -> AppResult<()> {
    if !discovery::supported(&id) {
        return Err(AppError::InvalidApp);
    }
    let snapshot = app.state::<Discovery>().snapshot();
    if snapshot.revision != revision {
        return Err(AppError::InventoryChanged);
    }
    let candidate = snapshot
        .candidates
        .get(id.as_str())
        .and_then(|c| c.first())
        .cloned()
        .ok_or(AppError::Unavailable)?;
    if !is_executable(&candidate.path) {
        return Err(AppError::Unavailable);
    }
    let mut rt = state.lock().await;
    rt.load(&app);
    let mut paths = rt.paths.clone();
    paths.insert(id, candidate.path);
    save_paths(&app, &paths)?;
    rt.paths = paths;
    app.state::<Discovery>()
        .watch_selected(rt.paths.values().cloned().collect());
    Ok(())
}

#[tauri::command]
///
/// # Errors
///
/// Devuelve un código estable ante selección inválida, servicio no disponible o rechazo de la operación, sin datos privados.
pub async fn choose_app(app: tauri::AppHandle, state: Shared<'_>, id: String) -> AppResult<bool> {
    candidates(&id)?;
    let (sender, receiver) = tokio::sync::oneshot::channel();
    app.dialog()
        .file()
        .set_title(crate::resident::texto(
            "Seleccionar aplicación NB",
            "Select NB application",
            "Selecionar aplicativo NB",
        ))
        .pick_file(move |file| {
            let _ = sender.send(file);
        });
    let Some(file) = receiver.await.map_err(|_| AppError::Unavailable)? else {
        return Ok(false);
    };
    let path = file
        .into_path()
        .map_err(|_| AppError::InvalidInput)?
        .canonicalize()
        .map_err(|_| AppError::InvalidInput)?;
    if !is_executable(&path) {
        return Err(AppError::InvalidInput);
    }
    let mut rt = state.lock().await;
    rt.load(&app);
    let mut paths = rt.paths.clone();
    paths.insert(id, path);
    save_paths(&app, &paths)?;
    rt.paths = paths;
    app.state::<Discovery>()
        .watch_selected(rt.paths.values().cloned().collect());
    Ok(true)
}

fn save_paths(app: &tauri::AppHandle, paths: &BTreeMap<String, PathBuf>) -> AppResult<()> {
    let config = config_path(app)?;
    std::fs::create_dir_all(config.parent().ok_or(AppError::StorageFailed)?)
        .map_err(|_| AppError::StorageFailed)?;
    let staging = config.with_extension(format!(
        "{}.tmp",
        String::from(local::new_session().map_err(|_| AppError::StorageFailed)?)
    ));
    let result = (|| -> AppResult<()> {
        use std::io::Write;
        let mut options = std::fs::OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        let mut file = options
            .open(&staging)
            .map_err(|_| AppError::StorageFailed)?;
        file.write_all(&serde_json::to_vec(paths).map_err(|_| AppError::StorageFailed)?)
            .map_err(|_| AppError::StorageFailed)?;
        file.sync_all().map_err(|_| AppError::StorageFailed)?;
        std::fs::rename(&staging, &config).map_err(|_| AppError::StorageFailed)?;
        #[cfg(unix)]
        std::fs::File::open(config.parent().ok_or(AppError::StorageFailed)?)
            .and_then(|file| file.sync_all())
            .map_err(|_| AppError::StorageFailed)?;
        Ok(())
    })();
    if result.is_err() {
        let _ = std::fs::remove_file(staging);
    }
    result
}

///
/// # Errors
///
/// Devuelve un código estable ante selección inválida, servicio no disponible o rechazo de la operación, sin datos privados.
pub async fn select_managed(app: &tauri::AppHandle, id: &str, path: PathBuf) -> AppResult<()> {
    let state = app.state::<Mutex<Runtime>>();
    let mut rt = state.lock().await;
    rt.load(app);
    let mut paths = rt.paths.clone();
    paths.insert(id.into(), path);
    save_paths(app, &paths)?;
    rt.paths = paths;
    app.state::<Discovery>()
        .watch_selected(rt.paths.values().cloned().collect());
    Ok(())
}

#[tauri::command]
///
/// # Errors
///
/// Devuelve un código estable ante selección inválida, servicio no disponible o rechazo de la operación, sin datos privados.
pub async fn open_app(app: tauri::AppHandle, state: Shared<'_>, id: String) -> AppResult<bool> {
    let mut rt = state.lock().await;
    rt.load(&app);
    let path = rt.resolve(&id, &app).await?;
    #[cfg(any(target_os = "linux", windows))]
    if matches!(id.as_str(), "nb.sound" | "nb.books" | "nb.selfcare")
        && let Some(ad) = anuncio_para_accion(&id, &path).await?
    {
        nb_capability::attachment::channel::activate(ad.invitation(), ad.pid())
            .await
            .map_err(|_| AppError::LinkFailed)?;
        return Ok(false);
    }
    if proceso_ya_abierto(&id, &path).await? {
        return Ok(false);
    }
    let mut command = Command::new(path);
    #[cfg(windows)]
    command.creation_flags(0x0800_0000);
    command
        .env_remove("WEBKIT_INSPECTOR_HTTP_SERVER")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|_| AppError::StartFailed)?;
    Ok(true)
}
#[cfg(target_os = "linux")]
fn already_running_for(id: &str, path: &Path) -> bool {
    if cfg!(debug_assertions) && std::env::var_os("NB_HUB_QA_DIR").is_some() {
        return already_running(path);
    }
    if id == "nb.books" {
        // Books sustituye su proceso por la edición AVX2 cuando el procesador la
        // admite (`exec`), así que el ejecutable vivo puede ser el hermano del
        // abierto. Se reconoce por los dos nombres, en la misma carpeta.
        let carpeta = path.parent();
        return std::fs::read_dir("/proc")
            .ok()
            .into_iter()
            .flatten()
            .filter_map(Result::ok)
            .any(|entry| {
                std::fs::read_link(entry.path().join("exe")).is_ok_and(|exe| {
                    exe == path
                        || (exe.parent() == carpeta
                            && exe
                                .file_name()
                                .is_some_and(|n| n == "nb-books" || n == "nb-books-avx2"))
                })
            });
    }
    if id != "nb.sound" {
        return already_running(path);
    }
    // Copias personales y administradas usan los mismos datos de la aplicación.
    // El nombre solo se usa como rechazo conservador, nunca como prueba de identidad.
    std::fs::read_dir("/proc")
        .ok()
        .into_iter()
        .flatten()
        .filter_map(Result::ok)
        .any(|entry| {
            std::fs::read_link(entry.path().join("exe"))
                .is_ok_and(|exe| exe == path || exe.file_name().is_some_and(|n| n == "nb-sound"))
        })
}
#[cfg(target_os = "linux")]
fn already_running(path: &Path) -> bool {
    std::fs::read_dir("/proc")
        .ok()
        .into_iter()
        .flatten()
        .filter_map(Result::ok)
        .any(|entry| std::fs::read_link(entry.path().join("exe")).is_ok_and(|p| p == path))
}
/// En macOS, la lista nativa de procesos (la misma API segura que en Windows).
#[cfg(target_os = "macos")]
fn already_running(path: &Path) -> bool {
    let Ok(esperada) = path.canonicalize() else {
        return false;
    };
    local::procesos::ejecutables_nativos(None).is_some_and(|lista| {
        lista
            .iter()
            .any(|actual| actual.canonicalize().is_ok_and(|actual| actual == esperada))
    })
}
#[cfg(not(any(target_os = "linux", windows, target_os = "macos")))]
fn already_running(_path: &Path) -> bool {
    false
}
#[allow(clippy::unused_async)]
async fn proceso_ya_abierto(_id: &str, ruta: &Path) -> AppResult<bool> {
    #[cfg(target_os = "linux")]
    return Ok(already_running_for(_id, ruta));
    #[cfg(windows)]
    return already_running(ruta).await;
    #[cfg(not(any(target_os = "linux", windows)))]
    Ok(already_running(ruta))
}

#[cfg(windows)]
async fn already_running(ruta: &Path) -> AppResult<bool> {
    use local::procesos_windows::{ejecutables, misma_ruta};
    let esperada = ruta.canonicalize().map_err(|_| AppError::StartFailed)?;
    let procesos = ejecutables(None).await.ok_or(AppError::StartFailed)?;
    Ok(procesos.iter().any(|actual| misma_ruta(actual, &esperada)))
}

fn expected_shared_app(id: &str) -> AppResult<&'static str> {
    match id {
        "nb.sound" => Ok("nb.sound"),
        "nb.books" => Ok("nb.books"),
        "nb.selfcare" => Ok("nb.selfcare"),
        _ => Err(AppError::InvalidApp),
    }
}

async fn connect_managed_app(
    app: &tauri::AppHandle,
    state: &Shared<'_>,
    app_id: &str,
    consent: bool,
) -> AppResult<()> {
    let app_id = expected_shared_app(app_id)?;
    if !consent {
        return Err(AppError::NoConsent);
    }
    let mut rt = state.lock().await;
    rt.load(app);
    if rt
        .link(app_id)
        .is_some_and(|l| l.provider.is_some() || l.pending_attachment.is_some())
    {
        return Err(AppError::AlreadyRunning);
    }
    let path = rt.resolve(app_id, app).await?;
    #[cfg(any(target_os = "linux", windows))]
    if let Some(ad) = anuncio_para_accion(app_id, &path).await? {
        let id = begin_attachment(&mut rt, app, &path, &ad).await?;
        let expected = ad.resource().clone();
        rt.link_mut(app_id).pending_attachment = Some(id.clone());
        drop(rt);
        return complete_attachment(state, app, app_id, id, expected).await;
    }
    if proceso_ya_abierto(app_id, &path).await? {
        return Err(AppError::AlreadyRunning);
    }
    let session = local::new_session().map_err(|_| AppError::LinkFailed)?;
    let credential = local::new_credential().map_err(|_| AppError::LinkFailed)?;
    let mut command = Command::new(&path);
    #[cfg(windows)]
    command.creation_flags(0x0800_0000);
    command.env_remove("WEBKIT_INSPECTOR_HTTP_SERVER");
    command
        .arg("--nb-hub")
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    // Exclusivamente en la validación aislada; el proceso normal conserva sus datos propios.
    #[cfg(debug_assertions)]
    if let Some(base) = std::env::var_os("NB_HUB_QA_DIR") {
        let base = PathBuf::from(base);
        if app_id == "nb.books" {
            command.env("NB_BOOKS_TEST_DIR", &base);
        } else if app_id == "nb.selfcare" {
            command.env("NB_SELFCARE_TEST_DIR", &base);
        } else {
            command
                .env("NB_SOUND_TEST_DIR", &base)
                .env("XDG_MUSIC_DIR", base.join("empty-music"))
                .env("XDG_DATA_HOME", base.join("xdg-data"))
                .env("XDG_CONFIG_HOME", base.join("xdg-config"))
                .env("XDG_CACHE_HOME", base.join("xdg-cache"));
        }
    }
    #[cfg(debug_assertions)]
    if let Some(inspector) = std::env::var_os("NB_HUB_QA_SOUND_INSPECTOR") {
        command.env("WEBKIT_INSPECTOR_HTTP_SERVER", inspector);
    }
    let mut child = command.spawn().map_err(|_| AppError::StartFailed)?;
    let pid = child.id().ok_or(AppError::StartFailed)?;
    let mut control = child.stdin.take().ok_or(AppError::StartFailed)?;
    write_frame(
        &mut control,
        &Bootstrap {
            session: session.clone(),
            credential: credential.clone(),
        },
    )
    .await
    .map_err(|_| AppError::LinkFailed)?;
    #[cfg(target_os = "linux")]
    if let Ok(result) = timeout(Duration::from_secs(5), async {
        loop {
            if let Some(ad) = discover_app(app_id, &path)? {
                return Ok::<_, AppError>(ad);
            }
            if child
                .try_wait()
                .map_err(|_| AppError::LinkFailed)?
                .is_some()
            {
                return Err(AppError::LinkFailed);
            }
            sleep(Duration::from_millis(100)).await;
        }
    })
    .await
    {
        let ad = result?;
        drop(control);
        let id = begin_attachment(&mut rt, app, &path, &ad).await?;
        let expected = ad.resource().clone();
        rt.link_mut(app_id).pending_attachment = Some(id.clone());
        drop(rt);
        drop(child);
        return complete_attachment(state, app, app_id, id, expected).await;
    }
    let owner = timeout(Duration::from_secs(30), async {
        loop {
            #[cfg(any(target_os = "linux", windows))]
            // En Windows, un anuncio antiguo no interrumpe el bootstrap del hijo.
            if let Some(ad) = discover_app(app_id, &path)?
                && (!cfg!(windows) || ad.pid() == pid)
            {
                return Ok(StartedOwner::Attachment(ad));
            }
            if child
                .try_wait()
                .map_err(|_| AppError::LinkFailed)?
                .is_some()
            {
                return Err(AppError::LinkFailed);
            }
            if let Ok((_, snapshot, renewable)) =
                OwnerClient::connect_with_renewal(&session, credential.clone(), pid).await
            {
                return Ok(StartedOwner::Legacy(snapshot, renewable));
            }
            sleep(Duration::from_millis(100)).await;
        }
    })
    .await
    .map_err(|_| AppError::LinkFailed)??;
    #[cfg(any(target_os = "linux", windows))]
    let (snapshot, renewable) = match owner {
        StartedOwner::Legacy(snapshot, renewable) => (snapshot, renewable),
        #[cfg(any(target_os = "linux", windows))]
        StartedOwner::Attachment(ad) => {
            drop(control);
            let id = begin_attachment(&mut rt, app, &path, &ad).await?;
            let expected = ad.resource().clone();
            rt.link_mut(app_id).pending_attachment = Some(id.clone());
            drop(rt);
            drop(child);
            return complete_attachment(state, app, app_id, id, expected).await;
        }
    };
    #[cfg(not(any(target_os = "linux", windows)))]
    let StartedOwner::Legacy(snapshot, renewable) = owner;
    if String::from(snapshot.key.app_id.clone()) != app_id
        || String::from(snapshot.key.capability_id.clone()) != "backup.frequency"
        || snapshot.key.major_version.get() != 1
        || String::from(snapshot.key.resource_id.clone()) != "schedule"
    {
        return Err(AppError::LinkFailed);
    }
    let key = snapshot.key;
    let host = rt.host().await?;
    if !matches!(
        host.call(AdminOperation::RegisterOwner {
            key: key.clone(),
            session,
            credential,
            pid
        })
        .await
        .map_err(|_| AppError::HostFailed)?,
        AdminOutcome::Registered
    ) {
        return Err(AppError::LinkFailed);
    }
    let (grant, credential) = host
        .grant(vec![
            Permission::ListCapabilities,
            Permission::ReadResource(key.clone()),
            Permission::ChangeResource(key.clone()),
            Permission::ObserveResource(key.clone()),
        ])
        .await
        .map_err(|_| AppError::HostFailed)?;
    let link = rt.link_mut(app_id);
    link.provider = Some(Provider {
        child: Some(child),
        control: Some(control),
        attachment: None,
        key,
        grant,
        credential,
        renew_at: Instant::now()
            + if renewable {
                nb_service::auth::GRANT_LIFETIME / 2
            } else {
                nb_service::auth::GRANT_LIFETIME
            },
        renewable,
    });
    link.remembered = true;
    link.revoked = false;
    let _ = save_app_links(app, &rt.links);
    Ok(())
}

async fn disconnect_managed_app(
    app: &tauri::AppHandle,
    state: &Shared<'_>,
    app_id: &str,
) -> AppResult<()> {
    let app_id = expected_shared_app(app_id)?;
    let mut rt = state.lock().await;
    rt.load(app);
    {
        let link = rt.link_mut(app_id);
        link.remembered = false;
        link.revoked = false;
    }
    let _ = save_app_links(app, &rt.links);
    if let Some(id) = rt
        .links
        .get_mut(app_id)
        .and_then(|l| l.pending_attachment.take())
    {
        let cancelled = match rt.host.as_mut() {
            Some(host) => matches!(
                host.call(AdminOperation::CancelAttachment { id }).await,
                Ok(AdminOutcome::AttachmentCancelled)
            ),
            None => true,
        };
        if !cancelled {
            rt.host = None;
        }
    }
    rt.release_provider(app_id).await;
    Ok(())
}

#[tauri::command]
///
/// # Errors
///
/// Devuelve un código estable ante selección inválida, servicio no disponible o rechazo de la operación, sin datos privados.
pub async fn connect_sound(
    app: tauri::AppHandle,
    state: Shared<'_>,
    consent: bool,
) -> AppResult<()> {
    connect_managed_app(&app, &state, "nb.sound", consent).await
}
#[tauri::command]
///
/// # Errors
///
/// Devuelve un código estable ante selección inválida, servicio no disponible o rechazo de la operación, sin datos privados.
pub async fn disconnect_sound(app: tauri::AppHandle, state: Shared<'_>) -> AppResult<()> {
    disconnect_managed_app(&app, &state, "nb.sound").await
}
#[tauri::command]
///
/// # Errors
///
/// Devuelve un código estable ante selección inválida, servicio no disponible o rechazo de la operación, sin datos privados.
pub async fn connect_books(
    app: tauri::AppHandle,
    state: Shared<'_>,
    consent: bool,
) -> AppResult<()> {
    connect_managed_app(&app, &state, "nb.books", consent).await
}
#[tauri::command]
///
/// # Errors
///
/// Devuelve un código estable ante selección inválida, servicio no disponible o rechazo de la operación, sin datos privados.
pub async fn disconnect_books(app: tauri::AppHandle, state: Shared<'_>) -> AppResult<()> {
    disconnect_managed_app(&app, &state, "nb.books").await
}
#[tauri::command]
/// Pide a NB SelfCare su consentimiento para compartir la frecuencia de sus copias.
/// Nunca accede a registros de salud: el único recurso es `backup.frequency`.
///
/// # Errors
///
/// Devuelve un código estable ante selección inválida, servicio no disponible o rechazo de la operación, sin datos privados.
pub async fn connect_selfcare(
    app: tauri::AppHandle,
    state: Shared<'_>,
    consent: bool,
) -> AppResult<()> {
    connect_managed_app(&app, &state, "nb.selfcare", consent).await
}
#[tauri::command]
///
/// # Errors
///
/// Devuelve un código estable ante selección inválida, servicio no disponible o rechazo de la operación, sin datos privados.
pub async fn disconnect_selfcare(app: tauri::AppHandle, state: Shared<'_>) -> AppResult<()> {
    disconnect_managed_app(&app, &state, "nb.selfcare").await
}

#[cfg(any(target_os = "linux", windows))]
async fn begin_attachment(
    rt: &mut Runtime,
    app: &tauri::AppHandle,
    path: &Path,
    ad: &local::rendezvous::Advertisement,
) -> AppResult<Epoch> {
    let directory = app
        .path()
        .app_data_dir()
        .map_err(|_| AppError::StorageFailed)?
        .join("local-identity");
    let host = rt.host().await?;
    if !matches!(
        host.call(AdminOperation::ConfigureIdentity {
            directory: PrivatePath::new(directory)
        })
        .await,
        Ok(AdminOutcome::IdentityConfigured)
    ) {
        return Err(AppError::HostFailed);
    }
    let id = match host
        .call(AdminOperation::BeginAttachment {
            spec: AttachmentSpec {
                key: ad.resource().clone(),
                invitation: ad.invitation().clone(),
                pid: std::num::NonZeroU32::new(ad.pid()).ok_or(AppError::LinkFailed)?,
                executable: PrivatePath::new(path.to_owned()),
            },
            consent: true,
        })
        .await
    {
        Ok(AdminOutcome::AttachmentStarted { id }) => id,
        _ => return Err(AppError::LinkFailed),
    };
    Ok(id)
}

#[cfg(any(target_os = "linux", windows))]
fn discover_app(
    app_id_str: &str,
    #[cfg_attr(windows, allow(unused_variables))] executable: &Path,
) -> AppResult<Option<local::rendezvous::Advertisement>> {
    let app = app_id_str
        .to_owned()
        .try_into()
        .map_err(|_| AppError::InvalidApp)?;
    #[cfg(debug_assertions)]
    let profile = if let Some(base) = std::env::var_os("NB_HUB_QA_DIR") {
        use sha2::{Digest, Sha256};
        #[cfg(unix)]
        use std::os::unix::ffi::OsStrExt;
        #[cfg(windows)]
        use std::os::windows::ffi::OsStrExt;
        let sub = if app_id_str == "nb.books" {
            "data"
        } else {
            "datos"
        };
        let data = PathBuf::from(base).join(sub);
        if !data.exists() {
            return Ok(None);
        }
        let canonica = data.canonicalize().map_err(|_| AppError::StorageFailed)?;
        #[cfg(unix)]
        let bytes = canonica.as_os_str().as_bytes();
        #[cfg(windows)]
        let bytes: Vec<u8> = canonica
            .as_os_str()
            .encode_wide()
            .flat_map(u16::to_le_bytes)
            .collect();
        format!("{:x}", Sha256::digest(bytes))
    } else {
        "default".to_owned()
    };
    #[cfg(not(debug_assertions))]
    let profile = "default".to_owned();
    let ad = local::rendezvous::discover(
        &app,
        &profile.try_into().map_err(|_| AppError::InvalidInput)?,
    )
    .map_err(|_| AppError::LinkFailed)?;
    #[cfg(target_os = "linux")]
    return ad
        .map(|ad| live_app_advertisement(app_id_str, ad, executable))
        .transpose()
        .map(Option::flatten);
    #[cfg(windows)]
    Ok(ad)
}

#[cfg(any(target_os = "linux", windows))]
#[allow(clippy::unused_async)]
async fn anuncio_para_accion(
    app_id: &str,
    ejecutable: &Path,
) -> AppResult<Option<local::rendezvous::Advertisement>> {
    let anuncio = discover_app(app_id, ejecutable)?;
    #[cfg(windows)]
    if let Some(anuncio) = anuncio {
        return live_app_advertisement(anuncio, ejecutable).await;
    }
    Ok(anuncio)
}

#[cfg(windows)]
async fn live_app_advertisement(
    anuncio: local::rendezvous::Advertisement,
    ejecutable: &Path,
) -> AppResult<Option<local::rendezvous::Advertisement>> {
    use local::procesos_windows::{ejecutables, misma_ruta};
    let esperada = ejecutable
        .canonicalize()
        .map_err(|_| AppError::LinkFailed)?;
    let rutas = ejecutables(Some(anuncio.pid()))
        .await
        .ok_or(AppError::LinkFailed)?;
    match rutas.first() {
        None => Ok(None),
        Some(actual) if misma_ruta(actual, &esperada) => Ok(Some(anuncio)),
        Some(_) => Err(AppError::LinkFailed),
    }
}

#[cfg(target_os = "linux")]
fn live_app_advertisement(
    app_id: &str,
    ad: local::rendezvous::Advertisement,
    executable: &Path,
) -> AppResult<Option<local::rendezvous::Advertisement>> {
    match std::fs::read_link(format!("/proc/{}/exe", ad.pid())) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Ok(actual)
            if executable.canonicalize().is_ok_and(|expected| {
                actual == expected
                    || (app_id == "nb.books"
                        && actual.parent() == expected.parent()
                        && actual
                            .file_name()
                            .and_then(|n| n.to_str())
                            .is_some_and(|n| n == "nb-books" || n == "nb-books-avx2")
                        && expected
                            .file_name()
                            .and_then(|n| n.to_str())
                            .is_some_and(|n| n == "nb-books" || n == "nb-books-avx2"))
            }) =>
        {
            Ok(Some(ad))
        }
        _ => Err(AppError::LinkFailed),
    }
}

#[cfg(any(target_os = "linux", windows))]
async fn complete_attachment(
    state: &Shared<'_>,
    app: &tauri::AppHandle,
    app_id: &str,
    id: Epoch,
    expected: ResourceKey,
) -> AppResult<()> {
    poll_attachment(
        state,
        app,
        app_id,
        id,
        expected,
        Duration::from_secs(120),
        Duration::from_millis(200),
    )
    .await
}

#[cfg(any(target_os = "linux", windows))]
async fn poll_attachment(
    state: &Shared<'_>,
    app: &tauri::AppHandle,
    app_id: &str,
    id: Epoch,
    expected: ResourceKey,
    limit: Duration,
    step: Duration,
) -> AppResult<()> {
    let result = timeout(limit, async {
        loop {
            let mut rt = state.lock().await;
            if rt.link(app_id).and_then(|l| l.pending_attachment.as_ref()) != Some(&id) {
                return Err(AppError::Cancelled);
            }
            let host = rt.host.as_mut().ok_or(AppError::HostFailed)?;
            let report = match host
                .call(AdminOperation::AttachmentStatus { id: id.clone() })
                .await
            {
                Ok(AdminOutcome::AttachmentReport(report)) => report,
                _ => return Err(AppError::HostFailed),
            };
            if report.id != id {
                return Err(AppError::HostFailed);
            }
            match report.result {
                AttachmentState::Pending => {}
                AttachmentState::Connected { key } if key == expected => {
                    let (grant, credential) = host
                        .grant(vec![
                            Permission::ListCapabilities,
                            Permission::ReadResource(key.clone()),
                            Permission::ChangeResource(key.clone()),
                            Permission::ObserveResource(key.clone()),
                        ])
                        .await
                        .map_err(|_| AppError::HostFailed)?;
                    let link = rt.link_mut(app_id);
                    link.provider = Some(Provider {
                        child: None,
                        control: None,
                        attachment: Some(id.clone()),
                        key,
                        grant,
                        credential,
                        renew_at: Instant::now() + nb_service::auth::GRANT_LIFETIME / 2,
                        renewable: true,
                    });
                    link.pending_attachment = None;
                    link.remembered = true;
                    link.revoked = false;
                    let _ = save_app_links(app, &rt.links);
                    return Ok(());
                }
                AttachmentState::Denied { reason } => {
                    if matches!(reason, AttachmentDenial::Revoked) {
                        let link = rt.link_mut(app_id);
                        link.remembered = false;
                        link.revoked = true;
                        let _ = save_app_links(app, &rt.links);
                    }
                    return Err(match reason {
                        AttachmentDenial::Revoked => AppError::AuthorizationRevoked,
                        AttachmentDenial::Expired => AppError::AuthorizationExpired,
                        AttachmentDenial::Rejected => AppError::AuthorizationRejected,
                        _ => AppError::Unavailable,
                    });
                }
                AttachmentState::Failed {
                    code: AttachmentFailure::IdentityUnavailable,
                } => return Err(AppError::IdentityUnavailable),
                AttachmentState::Cancelled => return Err(AppError::Cancelled),
                _ => return Err(AppError::LinkFailed),
            }
            drop(rt);
            sleep(step).await;
        }
    })
    .await
    .unwrap_or(Err(AppError::AuthorizationExpired));
    if result.is_err() {
        let mut rt = state.lock().await;
        if rt.link(app_id).and_then(|l| l.pending_attachment.as_ref()) == Some(&id) {
            rt.link_mut(app_id).pending_attachment = None;
            if let Some(host) = rt.host.as_mut()
                && !matches!(
                    host.call(AdminOperation::CancelAttachment { id }).await,
                    Ok(AdminOutcome::AttachmentCancelled)
                )
            {
                rt.host = None;
            }
        }
    }
    result
}
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
/// Frecuencia de copia y revisión confirmadas por la aplicación propietaria del recurso.
pub struct Frequency {
    cada_dias: u32,
    revision: Revision,
}
fn frequency(s: Snapshot<Value>) -> AppResult<Frequency> {
    Ok(Frequency {
        cada_dias: s
            .value
            .as_u64()
            .and_then(|v| u32::try_from(v).ok())
            .filter(|v| [0, 1, 7, 30].contains(v))
            .ok_or(AppError::LinkFailed)?,
        revision: s.revision,
    })
}
#[tauri::command]
///
/// # Errors
///
/// Devuelve un código estable ante selección inválida, servicio no disponible o rechazo de la operación, sin datos privados.
pub async fn read_frequency(state: Shared<'_>, app_id: Option<String>) -> AppResult<Frequency> {
    let target = expected_shared_app(app_id.as_deref().unwrap_or("nb.sound"))?;
    let (mut client, key) = {
        let mut rt = state.lock().await;
        let key = rt
            .link(target)
            .and_then(|l| l.provider.as_ref())
            .ok_or(AppError::Unavailable)?
            .key
            .clone();
        (rt.client_for(target).await?, key)
    };
    match timeout(
        Duration::from_secs(10),
        client.call(Operation::ReadResource { key }),
    )
    .await
    .map_err(|_| AppError::LinkFailed)?
    .map_err(|_| AppError::LinkFailed)?
    {
        ResultData::ResourceSnapshot(s) => frequency(s),
        _ => Err(AppError::Unavailable),
    }
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
/// Resultado confirmado de cambio que conserva la distinción de conflicto.
pub struct FrequencyChange {
    frequency: Frequency,
    conflict: bool,
}
#[tauri::command]
///
/// # Errors
///
/// Devuelve un código estable ante selección inválida, servicio no disponible o rechazo de la operación, sin datos privados.
pub async fn change_frequency(
    state: Shared<'_>,
    app_id: Option<String>,
    revision: Revision,
    days: u32,
) -> AppResult<FrequencyChange> {
    let target = expected_shared_app(app_id.as_deref().unwrap_or("nb.sound"))?;
    let (mut client, key) = {
        let mut rt = state.lock().await;
        let key = rt
            .link(target)
            .and_then(|l| l.provider.as_ref())
            .ok_or(AppError::Unavailable)?
            .key
            .clone();
        (rt.client_for(target).await?, key)
    };
    match timeout(
        Duration::from_secs(10),
        client.call(Operation::ChangeResource {
            key,
            expected: revision,
            command: days.into(),
        }),
    )
    .await
    .map_err(|_| AppError::LinkFailed)?
    .map_err(|_| AppError::LinkFailed)?
    {
        ResultData::ResourceChange(result) => {
            let (snapshot, conflict) = match result {
                ChangeResult::Applied(s) | ChangeResult::Unchanged(s) => (s, false),
                ChangeResult::Conflict(s) => (s, true),
            };
            Ok(FrequencyChange {
                frequency: frequency(snapshot)?,
                conflict,
            })
        }
        _ => Err(AppError::LinkFailed),
    }
}

#[tauri::command]
///
/// # Errors
///
/// Devuelve un código estable ante selección inválida, servicio no disponible o rechazo de la operación, sin datos privados.
pub async fn observe_frequency(
    state: Shared<'_>,
    app_id: Option<String>,
    after: Revision,
) -> AppResult<Option<Frequency>> {
    let target = expected_shared_app(app_id.as_deref().unwrap_or("nb.sound"))?;
    let (mut client, key) = {
        let mut rt = state.lock().await;
        let key = rt
            .link(target)
            .and_then(|l| l.provider.as_ref())
            .ok_or(AppError::Unavailable)?
            .key
            .clone();
        (rt.client_for(target).await?, key)
    };
    match timeout(
        Duration::from_secs(5),
        client.call(Operation::ObserveResource {
            key,
            after,
            wait_ms: 1500,
        }),
    )
    .await
    .map_err(|_| AppError::LinkFailed)?
    .map_err(|_| AppError::LinkFailed)?
    {
        ResultData::ResourceSnapshot(s) => frequency(s).map(Some),
        ResultData::ResourceNoChange => Ok(None),
        _ => Err(AppError::Unavailable),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mesh_reanuda_en_la_direccion_que_siga_existiendo() {
        let red = vec!["127.0.0.1".to_owned(), "192.168.1.5".to_owned()];
        assert_eq!(
            direccion_vigente("192.168.1.5", &red).as_deref(),
            Some("192.168.1.5")
        );
        assert_eq!(
            direccion_vigente("10.0.0.2", &red).as_deref(),
            Some("192.168.1.5")
        );
        assert_eq!(direccion_vigente("10.0.0.2", &[]), None);
    }
    #[tokio::test]
    #[ignore = "requiere NB_HUB_TEST_SERVICE con un nb-service compilado nativamente"]
    async fn actualizar_espera_el_cierre_del_proceso_host_real() {
        let service = std::env::var_os("NB_HUB_TEST_SERVICE").expect("missing native service");
        let host = Supervisor::start(Path::new(&service)).await.unwrap();
        let mut runtime = Runtime {
            host: Some(host),
            ..Runtime::default()
        };
        assert!(runtime.host.as_mut().unwrap().is_running());
        runtime.probe_host().await.unwrap();
        runtime.probe_host().await.unwrap();
        runtime.prepare_self_update().await.unwrap();
        assert!(runtime.host.is_none());
        runtime.host = Some(Supervisor::start(Path::new(&service)).await.unwrap());
        runtime.shutdown().await.unwrap();
        assert!(runtime.host().await.is_err());
        assert!(runtime.host.is_none());
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn un_anuncio_de_proceso_caido_no_impide_volver_a_iniciar_sound() {
        let key = ResourceKey {
            app_id: "nb.sound".to_owned().try_into().unwrap(),
            installation_id: "fixture".to_owned().try_into().unwrap(),
            capability_id: "backup.frequency".to_owned().try_into().unwrap(),
            major_version: std::num::NonZeroU16::MIN,
            resource_id: "schedule".to_owned().try_into().unwrap(),
        };
        let ad = local::rendezvous::Advertisement::new(local::new_session().unwrap(), key);
        let executable = std::env::current_exe().unwrap();
        assert!(
            live_app_advertisement("nb.sound", ad.clone(), &executable)
                .unwrap()
                .is_some()
        );
        let mut wire = serde_json::to_value(ad).unwrap();
        wire["pid"] = serde_json::json!(u32::MAX);
        let stale = serde_json::from_value(wire).unwrap();
        assert!(
            live_app_advertisement("nb.sound", stale, &executable)
                .unwrap()
                .is_none()
        );
    }
    #[test]
    fn no_se_anuncian_aplicaciones_sin_soporte_de_escritorio() {
        for id in ["nb.tv", "nb.capital", "nb.vault", "nb.memory"] {
            assert!(matches!(candidates(id), Err(AppError::InvalidApp)));
        }
        assert!(candidates("nb.sound").is_ok());
        assert!(candidates("nb.selfcare").is_ok());
        assert!(candidates("nb.books").is_ok());
    }
    #[cfg(unix)]
    #[test]
    fn un_archivo_sin_permiso_de_ejecucion_no_es_una_instalacion() {
        use std::os::unix::fs::PermissionsExt;
        let path = std::env::temp_dir().join(format!(
            "nb-hub-executable-{}",
            String::from(local::new_session().unwrap())
        ));
        struct Cleanup(PathBuf);
        impl Drop for Cleanup {
            fn drop(&mut self) {
                let _ = std::fs::remove_file(&self.0);
            }
        }
        let _cleanup = Cleanup(path.clone());
        std::fs::write(&path, b"test").unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600)).unwrap();
        assert!(!is_executable(&path));
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o700)).unwrap();
        assert!(is_executable(&path));
    }

    #[test]
    fn el_recordatorio_del_enlace_con_sound_se_conserva_y_retira() {
        let path = std::env::temp_dir().join(format!(
            "nb-hub-sound-link-{}.json",
            String::from(local::new_session().unwrap())
        ));
        struct Cleanup(PathBuf);
        impl Drop for Cleanup {
            fn drop(&mut self) {
                let _ = std::fs::remove_file(&self.0);
            }
        }
        let _cleanup = Cleanup(path.clone());
        assert!(!read_sound_link_file(&path));
        write_sound_link_file(&path, true).unwrap();
        assert!(read_sound_link_file(&path));
        write_sound_link_file(&path, false).unwrap();
        assert!(!read_sound_link_file(&path));
    }
}
