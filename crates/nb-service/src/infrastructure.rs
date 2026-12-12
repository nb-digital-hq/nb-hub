//! Coordinación de recursos compartidos; las apps conservan exportación, migración y restauración de dominio.
mod storage;
use nb_protocol::infrastructure::{Command, KeyStatus, PortsStatus, Reply, Secret};
use serde::{Deserialize, Serialize};
use std::{
    path::Path,
    sync::{Arc, Mutex, atomic::AtomicBool},
};
#[derive(Default)]
/// Coordina modelos, llave y puertos sin adquirir datos ni reglas de otras aplicaciones.
pub struct Manager {
    state: Option<State>,
}
struct State {
    models: nb_models::Manager,
    key: Option<nb_backup::SovereignKey>,
    pending: Option<nb_backup::SovereignKey>,
    token: Option<nb_ports::AnonymousToken>,
    account: String,
    record: Record,
    directory: storage::Directory,
    _lock: std::fs::File,
    backup_job: Arc<Mutex<Option<nb_protocol::infrastructure::BackupJob>>>,
    backup_task: Option<tokio::task::JoinHandle<()>>,
    backup_cancel: Arc<AtomicBool>,
}
#[derive(Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Record {
    schema: u16,
    installation: String,
    backup_persisted: bool,
    token_persisted: bool,
    queue: nb_ports::Queue,
}
impl State {
    fn key_status(&self) -> KeyStatus {
        KeyStatus {
            job: self.backup_job.lock().ok().and_then(|job| job.clone()),
            ready: self.key.is_some(),
            pending_confirmation: self.pending.is_some(),
            persisted: self.record.backup_persisted,
        }
    }
    fn save(&self) -> Result<(), String> {
        self.directory
            .replace(&serde_json::to_vec(&self.record).map_err(|_| "INFRA_STORAGE_FAILED")?)
            .map_err(|e| e.to_string())
    }
    fn token_entry(&self) -> Result<keyring::Entry, String> {
        keyring::Entry::new("NB Infrastructure Anonymous v1", &self.account)
            .map_err(|_| "PORT_KEYRING_UNAVAILABLE".into())
    }
    fn begin_backup(&mut self, operation: Command) -> Result<Reply, String> {
        if self.backup_task.as_ref().is_some_and(|h| !h.is_finished()) {
            return Err("BACKUP_BUSY".into());
        }
        let key = self.key.as_ref().ok_or("BACKUP_KEY_UNAVAILABLE")?.clone();
        let mut random = [0u8; 16];
        getrandom::fill(&mut random).map_err(|_| "INFRA_ENTROPY_FAILED")?;
        let id: String = random.iter().map(|b| format!("{b:02x}")).collect();
        self.backup_cancel = Arc::new(AtomicBool::new(false));
        let cancel = self.backup_cancel.clone();
        let job = self.backup_job.clone();
        *job.lock().map_err(|_| "BACKUP_BUSY")? = Some(nb_protocol::infrastructure::BackupJob {
            id: id.clone(),
            state: "running".into(),
            manifest: None,
            error: None,
        });
        self.backup_task = Some(tokio::task::spawn_blocking(move || {
            let result = match operation {
                Command::BackupCreate {
                    source,
                    destination,
                    app,
                } => nb_backup::create_cancellable(
                    &key,
                    source.as_path(),
                    destination.as_path(),
                    &app,
                    nb_backup::ExportKind::UserExport,
                    None,
                    Some(&cancel),
                ),
                Command::BackupVerify { source } => {
                    nb_backup::verify_cancellable(&key, source.as_path(), Some(&cancel))
                }
                Command::BackupRestore {
                    source,
                    destination,
                } => nb_backup::restore_cancellable(
                    &key,
                    source.as_path(),
                    destination.as_path(),
                    Some(&cancel),
                ),
                _ => unreachable!(),
            };
            if let Ok(mut state) = job.lock()
                && let Some(j) = state.as_mut()
            {
                match result {
                    Ok(m) => {
                        j.state = "completed".into();
                        j.manifest = Some(m)
                    }
                    Err(e) => {
                        j.state = "failed".into();
                        j.error = Some(e.to_string());
                    }
                }
            }
        }));
        Ok(Reply::BackupStarted { id })
    }
    fn command(&mut self, c: Command) -> Result<Reply, String> {
        Ok(match c {
            Command::Status => Reply::State {
                models: self.models.status().map_err(|e| e.to_string())?,
                backup: self.key_status(),
                ports: PortsStatus {
                    remote_configured: false,
                    token_present: self.token.is_some(),
                    token_persisted: self.record.token_persisted,
                    jobs: self.record.queue.jobs.clone(),
                },
            },
            Command::ModelsImport {
                body,
                signature,
                publisher,
                consent,
            } => {
                self.models
                    .import(&body, &signature, &publisher, consent)
                    .map_err(|e| e.to_string())?;
                Reply::Ack
            }
            Command::ModelsPrepare {
                id,
                development_loopback,
            } => {
                self.models
                    .prepare(&id, development_loopback)
                    .map_err(|e| e.to_string())?;
                Reply::Ack
            }
            Command::ModelsPause { id } => {
                self.models.pause(&id).map_err(|e| e.to_string())?;
                Reply::Ack
            }
            Command::ModelsRemove { id } => {
                self.models.remove(&id).map_err(|e| e.to_string())?;
                Reply::Ack
            }
            Command::BackupGenerate { words } => {
                if self.record.backup_persisted {
                    return Err("BACKUP_KEY_ALREADY_STORED".into());
                }
                let key = nb_backup::SovereignKey::generate(words).map_err(|e| e.to_string())?;
                let phrase = key.reveal();
                self.pending = Some(key);
                Reply::Seed {
                    phrase: Secret(phrase),
                    words: words as usize,
                }
            }
            Command::BackupImport { phrase } => {
                if self.record.backup_persisted {
                    return Err("BACKUP_KEY_ALREADY_STORED".into());
                }
                self.pending =
                    Some(nb_backup::SovereignKey::parse(&phrase.0).map_err(|e| e.to_string())?);
                Reply::Key {
                    state: self.key_status(),
                }
            }
            Command::BackupReveal => {
                let k = self
                    .pending
                    .as_ref()
                    .or(self.key.as_ref())
                    .ok_or("BACKUP_KEY_UNAVAILABLE")?;
                let phrase = k.reveal();
                let words = phrase.split_whitespace().count();
                Reply::Seed {
                    phrase: Secret(phrase),
                    words,
                }
            }
            Command::BackupConfirm { phrase, store } => {
                let k = self
                    .pending
                    .as_ref()
                    .ok_or("BACKUP_CONFIRMATION_REQUIRED")?;
                if !k.matches(&phrase.0) {
                    return Err("BACKUP_CONFIRMATION_REQUIRED".into());
                }
                // No sobrescribir una custodia existente al confirmar otra llave sin retirarla antes.
                if store && self.record.backup_persisted {
                    return Err("BACKUP_KEY_ALREADY_STORED".into());
                }
                if store {
                    k.store(&self.account).map_err(|e| e.to_string())?;
                    self.record.backup_persisted = true;
                    if let Err(e) = self.save() {
                        let _ = nb_backup::SovereignKey::forget(&self.account);
                        self.record.backup_persisted = false;
                        return Err(e);
                    }
                }
                self.key = self.pending.take();
                Reply::Key {
                    state: self.key_status(),
                }
            }
            Command::BackupLoad => {
                if !self.record.backup_persisted {
                    return Err("BACKUP_KEY_UNAVAILABLE".into());
                }
                self.key =
                    Some(nb_backup::SovereignKey::load(&self.account).map_err(|e| e.to_string())?);
                Reply::Key {
                    state: self.key_status(),
                }
            }
            Command::BackupForget => {
                if self.record.backup_persisted {
                    nb_backup::SovereignKey::forget(&self.account).map_err(|e| e.to_string())?;
                    self.record.backup_persisted = false;
                    self.save()?;
                }
                self.key = None;
                self.pending = None;
                Reply::Key {
                    state: self.key_status(),
                }
            }
            Command::BackupLock => {
                self.key = None;
                self.pending = None;
                Reply::Key {
                    state: self.key_status(),
                }
            }
            operation @ (Command::BackupCreate { .. }
            | Command::BackupVerify { .. }
            | Command::BackupRestore { .. }) => self.begin_backup(operation)?,
            Command::PortsToken { token, persist } => {
                if self.record.token_persisted && !persist {
                    return Err("PORT_TOKEN_ALREADY_STORED".into());
                }
                let value = nb_ports::AnonymousToken::parse(&token.0).map_err(|e| e.to_string())?;
                if persist {
                    self.token_entry()?
                        .set_password(value.secret())
                        .map_err(|_| "PORT_KEYRING_UNAVAILABLE")?;
                    if !self.record.token_persisted {
                        self.record.token_persisted = true;
                        if let Err(error) = self.save() {
                            let _ = self.token_entry()?.delete_credential();
                            self.record.token_persisted = false;
                            return Err(error);
                        }
                    }
                }
                self.token = Some(value);
                Reply::Ack
            }
            Command::PortsLoad => {
                if !self.record.token_persisted {
                    return Err("PORT_TOKEN_UNAVAILABLE".into());
                }
                let value = zeroize::Zeroizing::new(
                    self.token_entry()?
                        .get_password()
                        .map_err(|_| "PORT_KEYRING_UNAVAILABLE")?,
                );
                self.token =
                    Some(nb_ports::AnonymousToken::parse(&value).map_err(|e| e.to_string())?);
                Reply::Ack
            }
            Command::PortsForget => {
                if self.record.token_persisted {
                    match self.token_entry()?.delete_credential() {
                        Ok(()) | Err(keyring::v1::Error::NoEntry) => (),
                        Err(_) => return Err("PORT_KEYRING_UNAVAILABLE".into()),
                    };
                    self.record.token_persisted = false;
                    self.save()?;
                }
                self.token = None;
                Reply::Ack
            }
            Command::Estimate { input } => Reply::Estimate {
                estimate: nb_ports::estimate(&input).map_err(|e| e.to_string())?,
            },
            Command::Enqueue {
                input,
                estimate_id,
                consent,
            } => {
                self.record
                    .queue
                    .enqueue(&input, &estimate_id, consent)
                    .map_err(|e| e.to_string())?;
                if let Err(e) = self.save() {
                    self.record.queue.jobs.pop();
                    return Err(e);
                }
                Reply::Ack
            }
            Command::Dequeue { id } => {
                self.record.queue.remove(&id);
                self.save()?;
                Reply::Ack
            }
            Command::Execute { id } => {
                self.record.queue.execute(&id).map_err(|e| e.to_string())?;
                Reply::Ack
            }
        })
    }
}
impl Manager {
    /// Abre un perfil exclusivo y sus referencias públicas de custodia.
    ///
    /// # Errors
    ///
    /// Rechaza entradas, permisos, proceso, estado del canal o persistencia que impidan confirmar la operación.
    pub fn configure(&mut self, root: &Path) -> Result<(), String> {
        if self.state.is_some() {
            return Err("INFRA_ALREADY_CONFIGURED".into());
        }
        let directory = storage::Directory::open(root, true).map_err(|e| e.to_string())?;
        let lock = directory.lock().map_err(|e| e.to_string())?;
        let record = match directory.read().map_err(|e| e.to_string())? {
            Some(b) => serde_json::from_slice::<Record>(&b).map_err(|_| "INFRA_STORAGE_INVALID")?,
            None => {
                let mut bytes = [0u8; 32];
                getrandom::fill(&mut bytes).map_err(|_| "INFRA_ENTROPY_FAILED")?;
                let record = Record {
                    schema: 1,
                    installation: bytes.iter().map(|b| format!("{b:02x}")).collect(),
                    ..Default::default()
                };
                directory
                    .replace(&serde_json::to_vec(&record).map_err(|_| "INFRA_STORAGE_FAILED")?)
                    .map_err(|e| e.to_string())?;
                record
            }
        };
        if record.schema != 1
            || record.queue.jobs.len() > 32
            || record
                .queue
                .jobs
                .iter()
                .any(|j| j.state != "pending_local" || j.estimate.remote_configured)
        {
            return Err("INFRA_STORAGE_INVALID".into());
        }
        if record.installation.len() != 64
            || !record
                .installation
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
        {
            return Err("INFRA_STORAGE_INVALID".into());
        }
        let account = record.installation.clone();
        let models = nb_models::Manager::open(&root.join("models")).map_err(|e| e.to_string())?;
        self.state = Some(State {
            models,
            key: None,
            pending: None,
            token: None,
            account,
            record,
            directory,
            _lock: lock,
            backup_job: Default::default(),
            backup_task: None,
            backup_cancel: Arc::new(AtomicBool::new(false)),
        });
        Ok(())
    }
    /// Despacha la administración de recursos compartidos y convierte fallos a códigos sin secretos.
    pub fn command(&mut self, c: Command) -> Reply {
        match self.state.as_mut() {
            Some(s) => s.command(c).unwrap_or_else(|code| Reply::Error { code }),
            None => Reply::Error {
                code: "INFRA_NOT_CONFIGURED".into(),
            },
        }
    }
    /// Verifica un modelo y concede una referencia temporal de solo lectura.
    ///
    /// # Errors
    ///
    /// Rechaza entradas, permisos, proceso, estado del canal o persistencia que impidan confirmar la operación.
    pub fn resolve(
        &mut self,
        id: &str,
    ) -> Result<nb_protocol::infrastructure::ModelReference, String> {
        self.state
            .as_mut()
            .ok_or("INFRA_NOT_CONFIGURED")?
            .models
            .reference(id)
            .map_err(|e| e.to_string())
    }
    /// Cancela trabajos, espera sus workers y borra secretos de sesión antes de salir.
    pub async fn shutdown(&mut self) {
        if let Some(s) = self.state.as_mut() {
            s.backup_cancel
                .store(true, std::sync::atomic::Ordering::Relaxed);
            if let Some(task) = s.backup_task.take() {
                let _ = task.await;
            }
            s.models.shutdown().await;
            s.key = None;
            s.pending = None;
            s.token = None;
        }
    }
}
