//! Adhesión asíncrona del host: el llavero y el consentimiento no bloquean administración.
use crate::broker::Broker;
#[cfg(any(target_os = "linux", windows))]
use nb_capability::{
    attachment::{
        Access, AttachmentError,
        channel::{self, ChannelError, Denial},
    },
    port::Control,
};
#[cfg(any(target_os = "linux", windows))]
use nb_protocol::{
    attachment::AttachmentDenial,
    frame::{read_frame, write_frame},
};
use nb_protocol::{
    attachment::{
        AttachmentFailure, AttachmentReport, AttachmentSpec, AttachmentState, PrivatePath,
    },
    capability::{Epoch, ResourceKey},
    host::AdminError,
    local,
};
use std::sync::{Arc, Mutex};
#[cfg(any(target_os = "linux", windows))]
use std::time::Duration;
#[cfg(any(target_os = "linux", windows))]
use tokio::time::{sleep, timeout};
use tokio::{sync::watch, task::JoinHandle};

type Shared = Arc<Mutex<AttachmentState>>;
/// Coordina intentos de adhesión sin sustituir el consentimiento del propietario.
pub(crate) struct Manager {
    directory: Option<PrivatePath>,
    jobs: Vec<Job>,
    broker: Broker,
}
struct Job {
    id: Epoch,
    key: ResourceKey,
    state: Shared,
    task: Option<JoinHandle<()>>,
    stop: watch::Sender<bool>,
}
fn supported_attachment_key(key: &ResourceKey) -> bool {
    let app = String::from(key.app_id.clone());
    matches!(app.as_str(), "nb.sound" | "nb.books" | "nb.selfcare")
        && String::from(key.capability_id.clone()) == "backup.frequency"
        && key.major_version.get() == 1
        && String::from(key.resource_id.clone()) == "schedule"
}
impl Manager {
    /// Asocia el gestor al registro de capacidades del host.
    pub fn new(broker: Broker) -> Self {
        Self {
            directory: None,
            jobs: Vec::new(),
            broker,
        }
    }
    /// Fija el almacén propio de identidad antes de iniciar retos de adhesión.
    ///
    /// # Errors
    ///
    /// Rechaza entradas, permisos, proceso, estado del canal o persistencia que impidan confirmar la operación.
    pub fn configure(&mut self, directory: PrivatePath) -> Result<(), AdminError> {
        if !directory.as_path().is_absolute() {
            return Err(AdminError::OwnerMismatch);
        }
        if let Some(current) = &self.directory {
            if current.as_path() != directory.as_path() {
                return Err(AdminError::OwnerMismatch);
            }
        } else {
            self.directory = Some(directory);
        }
        Ok(())
    }
    /// Comprueba si el recurso ya pertenece a un intento o vínculo gestionado.
    pub fn owns(&self, key: &ResourceKey) -> bool {
        self.jobs
            .iter()
            .any(|job| &job.key == key && job.task.as_ref().is_some_and(|task| !task.is_finished()))
    }
    /// Inicia verificación de identidad y consentimiento para el recurso solicitado.
    ///
    /// # Errors
    ///
    /// Rechaza entradas, permisos, proceso, estado del canal o persistencia que impidan confirmar la operación.
    pub async fn begin(
        &mut self,
        spec: AttachmentSpec,
        consent: bool,
    ) -> Result<Epoch, AdminError> {
        if !consent {
            return Err(AdminError::InvalidPermissions);
        }
        if !supported_attachment_key(&spec.key) || !spec.executable.as_path().is_absolute() {
            return Err(AdminError::OwnerMismatch);
        }
        if self.owns(&spec.key) {
            return Err(AdminError::OwnerLimit);
        }
        let directory = self
            .directory
            .clone()
            .ok_or(AdminError::AttachmentNotConfigured)?;
        let mut stale = Vec::new();
        self.jobs.retain_mut(|job| {
            let keep = job.key != spec.key && job.task.as_ref().is_some_and(|t| !t.is_finished());
            if !keep && let Some(task) = job.task.take() {
                stale.push(task);
            }
            keep
        });
        for task in stale {
            let _ = task.await;
        }
        let id = local::new_session().map_err(|_| AdminError::EntropyUnavailable)?;
        let state = Arc::new(Mutex::new(AttachmentState::Pending));
        let (stop, stopped) = watch::channel(false);
        let task = tokio::spawn(worker(
            directory,
            spec.clone(),
            self.broker.clone(),
            Arc::clone(&state),
            stopped,
        ));
        self.jobs.push(Job {
            id: id.clone(),
            key: spec.key,
            state,
            task: Some(task),
            stop,
        });
        Ok(id)
    }
    /// Lee el estado real del intento, sin anunciarlo como vínculo confirmado antes de tiempo.
    ///
    /// # Errors
    ///
    /// Rechaza entradas, permisos, proceso, estado del canal o persistencia que impidan confirmar la operación.
    pub fn report(&self, id: &Epoch) -> Result<AttachmentReport, AdminError> {
        let job = self
            .jobs
            .iter()
            .find(|job| &job.id == id)
            .ok_or(AdminError::AttachmentNotFound)?;
        let state = job.state.lock().map_err(|_| AdminError::OwnerUnavailable)?;
        let result = if job.task.as_ref().is_none_or(JoinHandle::is_finished)
            && matches!(
                *state,
                AttachmentState::Pending | AttachmentState::Connected { .. }
            ) {
            AttachmentState::Failed {
                code: AttachmentFailure::Internal,
            }
        } else {
            state.clone()
        };
        Ok(AttachmentReport {
            id: id.clone(),
            result,
        })
    }
    /// Cancela el intento y retira una activación incompleta cuando corresponde.
    ///
    /// # Errors
    ///
    /// Rechaza entradas, permisos, proceso, estado del canal o persistencia que impidan confirmar la operación.
    pub async fn cancel(&mut self, id: &Epoch) -> Result<(), AdminError> {
        let job = self
            .jobs
            .iter_mut()
            .find(|job| &job.id == id)
            .ok_or(AdminError::AttachmentNotFound)?;
        set(&job.state, AttachmentState::Cancelled);
        job.stop.send_replace(true);
        if let Some(task) = job.task.take() {
            task.abort();
            let _ = task.await;
        }
        Ok(())
    }
    /// Retira el vínculo propietario y su entrada del registro.
    pub async fn unregister(&mut self, key: &ResourceKey) {
        let ids: Vec<Epoch> = self
            .jobs
            .iter()
            .filter(|job| &job.key == key)
            .map(|job| job.id.clone())
            .collect();
        for id in ids {
            let _ = self.cancel(&id).await;
        }
    }
}

#[cfg(test)]
mod tests;
impl Drop for Manager {
    fn drop(&mut self) {
        for job in &self.jobs {
            job.stop.send_replace(true);
            if let Some(task) = &job.task {
                task.abort();
            }
        }
    }
}
fn set(state: &Shared, value: AttachmentState) {
    if let Ok(mut state) = state.lock() {
        *state = value;
    }
}
fn failed(state: &Shared, code: AttachmentFailure) {
    set(state, AttachmentState::Failed { code });
}
#[cfg(any(target_os = "linux", windows))]
struct Registration {
    broker: Broker,
    key: ResourceKey,
    state: Shared,
}
#[cfg(any(target_os = "linux", windows))]
impl Drop for Registration {
    fn drop(&mut self) {
        self.broker.unregister(&self.key);
        if let Ok(mut state) = self.state.lock()
            && matches!(*state, AttachmentState::Connected { .. })
        {
            *state = AttachmentState::Disconnected;
        }
    }
}
#[cfg(target_os = "linux")]
fn owner_matches(spec: &AttachmentSpec) -> bool {
    let same_executable = std::fs::read_link(format!("/proc/{}/exe", spec.pid))
        .ok()
        .zip(spec.executable.as_path().canonicalize().ok())
        .is_some_and(|(actual, expected)| {
            actual == expected
                || (String::from(spec.key.app_id.clone()) == "nb.books"
                    && actual.parent() == expected.parent()
                    && actual
                        .file_name()
                        .and_then(|n| n.to_str())
                        .is_some_and(|n| n == "nb-books" || n == "nb-books-avx2")
                    && expected
                        .file_name()
                        .and_then(|n| n.to_str())
                        .is_some_and(|n| n == "nb-books" || n == "nb-books-avx2"))
        });
    // /proc también acepta TID. El peer del socket acredita el PID del proceso,
    // por lo que un hilo no debe hacer abrir el llavero como si fuera otro owner.
    same_executable
        && std::fs::read_to_string(format!("/proc/{}/status", spec.pid))
            .ok()
            .and_then(|status| {
                status.lines().find_map(|line| {
                    line.strip_prefix("Tgid:")
                        .and_then(|value| value.trim().parse::<u32>().ok())
                })
            })
            == Some(spec.pid.get())
}
#[cfg(windows)]
async fn owner_matches(spec: &AttachmentSpec) -> bool {
    use local::procesos_windows::{ejecutables, misma_ruta};
    let Ok(esperada) = spec.executable.as_path().canonicalize() else {
        return false;
    };
    ejecutables(Some(spec.pid.get()))
        .await
        .is_some_and(|rutas| rutas.iter().any(|actual| misma_ruta(actual, &esperada)))
}

#[cfg(not(any(target_os = "linux", windows)))]
async fn worker(
    _: PrivatePath,
    _: AttachmentSpec,
    _: Broker,
    state: Shared,
    _: watch::Receiver<bool>,
) {
    failed(&state, AttachmentFailure::Unsupported);
}
#[cfg(any(target_os = "linux", windows))]
async fn worker(
    directory: PrivatePath,
    spec: AttachmentSpec,
    broker: Broker,
    state: Shared,
    mut stop: watch::Receiver<bool>,
) {
    #[cfg(target_os = "linux")]
    let coincide = {
        let check = spec.clone();
        tokio::task::spawn_blocking(move || owner_matches(&check))
            .await
            .unwrap_or(false)
    };
    #[cfg(windows)]
    let coincide = owner_matches(&spec).await;
    if !coincide {
        failed(&state, AttachmentFailure::OwnerMismatch);
        return;
    }
    let identity = match tokio::task::spawn_blocking(move || {
        nb_identity::load_or_create(directory.as_path(), true)
    })
    .await
    {
        Ok(Ok(identity)) => identity,
        _ => {
            failed(&state, AttachmentFailure::IdentityUnavailable);
            return;
        }
    };
    let result = channel::connect(
        &spec.invitation,
        spec.pid.get(),
        &spec.key,
        identity.public(),
        Access::ALL,
        |challenge, participants| {
            identity
                .prove(challenge, &spec.key, Access::ALL, participants)
                .map_err(|error| match error {
                    nb_identity::Error::Attachment(error) => error,
                    _ => AttachmentError::Invalid,
                })
        },
    )
    .await;
    drop(identity);
    let accepted = match result {
        Ok(accepted) => accepted,
        Err(ChannelError::Denied(reason)) => {
            let reason = match reason {
                Denial::Rejected => AttachmentDenial::Rejected,
                Denial::Busy => AttachmentDenial::Busy,
                Denial::Unavailable => AttachmentDenial::Unavailable,
                Denial::Expired => AttachmentDenial::Expired,
                Denial::Revoked => AttachmentDenial::Revoked,
            };
            set(&state, AttachmentState::Denied { reason });
            return;
        }
        Err(_) => {
            failed(&state, AttachmentFailure::OwnerUnavailable);
            return;
        }
    };
    if broker
        .register(
            spec.key.clone(),
            accepted.bootstrap.session,
            accepted.bootstrap.credential,
            spec.pid.get(),
        )
        .await
        .is_err()
    {
        failed(&state, AttachmentFailure::OwnerMismatch);
        return;
    }
    let _registration = Registration {
        broker,
        key: spec.key.clone(),
        state: Arc::clone(&state),
    };
    set(&state, AttachmentState::Connected { key: spec.key });
    let (mut reader, mut writer) = tokio::io::split(accepted.control);
    loop {
        if *stop.borrow_and_update() {
            break;
        }
        tokio::select! {
            _ = stop.changed() => break,
            _ = read_frame::<_, Control>(&mut reader) => break,
            () = sleep(Duration::from_secs(450)) => {
                if !matches!(timeout(Duration::from_secs(5), write_frame(&mut writer, &Control::Renew)).await, Ok(Ok(()))) { break; }
            },
        }
    }
}
