//! Supervisión, autorización y sesiones comunes a los transportes locales.

use crate::{
    HANDSHAKE_TIMEOUT, ServiceError, SharedAuthority, WRITE_TIMEOUT,
    auth::{Authority, GRANT_LIFETIME},
    serve_session,
};
use nb_protocol::local as transport;
use nb_protocol::{
    MAX_REQUEST_ID,
    client::Client,
    frame::{read_frame, write_frame},
    host::{
        AdminError, AdminOperation, AdminOutcome, AdminRequest, AdminResponse, Authenticate,
        Authentication, Credential, HostReady,
    },
};

use std::{
    path::Path,
    sync::{Arc, Mutex},
};
use tokio::{
    io::{AsyncRead, AsyncWrite, ReadHalf, WriteHalf, split},
    task::JoinSet,
    time::timeout,
};

pub use transport::{TRANSPORT_NAME, endpoint_is_closed, validate_endpoint};
/// Cliente autenticado sobre el transporte compilado para el sistema operativo.
pub type LocalClient = Client<ReadHalf<transport::Stream>, WriteHalf<transport::Stream>>;
pub use transport::MAX_SESSIONS;

/// Ruta y PID esperado proceden del supervisor que inició el proceso, no del servidor.
///
/// # Errors
///
/// Rechaza versión, autenticación, identidad de proceso o transporte inválidos durante la negociación.
pub async fn connect(
    path: &Path,
    credential: Credential,
    expected_pid: u32,
) -> Result<LocalClient, ServiceError> {
    if expected_pid == 0 {
        return Err(ServiceError::AccessDenied);
    }
    let mut stream = transport::connect_endpoint(path, expected_pid).await?;
    timeout(HANDSHAKE_TIMEOUT, async {
        write_frame(&mut stream, &Authenticate { credential }).await?;
        let result: Option<Authentication> = read_frame(&mut stream).await?;
        if result != Some(Authentication::Authenticated) {
            return Err(ServiceError::AccessDenied);
        }
        Ok(())
    })
    .await
    .map_err(|_| ServiceError::Timeout)??;
    let (reader, writer) = split(stream);
    timeout(HANDSHAKE_TIMEOUT, Client::connect(reader, writer))
        .await
        .map_err(|_| ServiceError::Timeout)?
        .map_err(|_| ServiceError::AccessDenied)
}

///
/// # Errors
///
/// Rechaza entradas, permisos, proceso, estado del canal o persistencia que impidan confirmar la operación.
pub async fn run<R, W>(reader: R, mut writer: W) -> Result<(), ServiceError>
where
    R: AsyncRead + Unpin,
    W: AsyncWrite + Unpin,
{
    let endpoint = transport::Endpoint::bind()?;
    let authority = Arc::new(Mutex::new(Authority::default()));
    let broker = crate::broker::Broker::default();
    timeout(
        WRITE_TIMEOUT,
        write_frame(
            &mut writer,
            &HostReady {
                endpoint: endpoint.path().to_owned(),
            },
        ),
    )
    .await
    .map_err(|_| ServiceError::Timeout)??;
    let mesh = Arc::new(tokio::sync::Mutex::new(nb_mesh::Manager::default()));
    let infrastructure = Arc::new(tokio::sync::Mutex::new(
        crate::infrastructure::Manager::default(),
    ));
    let result = tokio::select! {
        result = control(reader, writer, authority.clone(), broker.clone(), mesh.clone(),infrastructure.clone()) => result,
        result = accept(&endpoint, authority, broker,mesh.clone(),infrastructure.clone()) => result,
    };
    infrastructure.lock().await.shutdown().await;
    mesh.lock().await.stop().await;
    result
}

async fn control<R, W>(
    mut reader: R,
    mut writer: W,
    authority: SharedAuthority,
    broker: crate::broker::Broker,
    mesh: Arc<tokio::sync::Mutex<nb_mesh::Manager>>,
    infrastructure: Arc<tokio::sync::Mutex<crate::infrastructure::Manager>>,
) -> Result<(), ServiceError>
where
    R: AsyncRead + Unpin,
    W: AsyncWrite + Unpin,
{
    let mut last_id = 0;
    let mut attachments = crate::attachment::Manager::new(broker.clone());
    loop {
        let Some(request): Option<AdminRequest> = read_frame(&mut reader).await? else {
            return Ok(());
        };
        let mut close = false;
        let outcome = if request.id == 0 || request.id > MAX_REQUEST_ID || request.id <= last_id {
            close = true;
            AdminOutcome::Error {
                code: AdminError::InvalidRequestId,
            }
        } else {
            last_id = request.id;
            if let AdminOperation::ConfigureInfrastructure { directory } = request.operation {
                match infrastructure.lock().await.configure(directory.as_path()) {
                    Ok(()) => AdminOutcome::InfrastructureConfigured,
                    Err(_) => AdminOutcome::Error {
                        code: AdminError::InfrastructureUnavailable,
                    },
                }
            } else if let AdminOperation::Infrastructure { command } = request.operation {
                {
                    let manager = infrastructure.clone();
                    AdminOutcome::Infrastructure(
                        tokio::task::spawn_blocking(move || {
                            manager.blocking_lock().command(command)
                        })
                        .await
                        .map_err(|_| ServiceError::AuthorityUnavailable)?,
                    )
                }
            } else if let AdminOperation::ConfigureMesh { directory } = request.operation {
                match mesh.lock().await.configure(directory.as_path().to_owned()) {
                    Ok(()) => AdminOutcome::MeshConfigured,
                    Err(_) => AdminOutcome::Error {
                        code: AdminError::MeshUnavailable,
                    },
                }
            } else if let AdminOperation::Mesh { command } = request.operation {
                AdminOutcome::Mesh(mesh.lock().await.command(command).await)
            } else if let AdminOperation::ConfigureIdentity { directory } = request.operation {
                match attachments.configure(directory) {
                    Ok(()) => AdminOutcome::IdentityConfigured,
                    Err(code) => AdminOutcome::Error { code },
                }
            } else if let AdminOperation::BeginAttachment { spec, consent } = request.operation {
                match attachments.begin(spec, consent).await {
                    Ok(id) => AdminOutcome::AttachmentStarted { id },
                    Err(code) => AdminOutcome::Error { code },
                }
            } else if let AdminOperation::AttachmentStatus { id } = request.operation {
                match attachments.report(&id) {
                    Ok(report) => AdminOutcome::AttachmentReport(report),
                    Err(code) => AdminOutcome::Error { code },
                }
            } else if let AdminOperation::CancelAttachment { id } = request.operation {
                match attachments.cancel(&id).await {
                    Ok(()) => AdminOutcome::AttachmentCancelled,
                    Err(code) => AdminOutcome::Error { code },
                }
            } else if let AdminOperation::RegisterOwner {
                key,
                session,
                credential,
                pid,
            } = request.operation
            {
                match if attachments.owns(&key) {
                    Err(AdminError::OwnerLimit)
                } else {
                    broker.register(key, session, credential, pid).await
                } {
                    Ok(()) => AdminOutcome::Registered,
                    Err(code) => AdminOutcome::Error { code },
                }
            } else if let AdminOperation::UnregisterOwner { key } = request.operation {
                attachments.unregister(&key).await;
                broker.unregister(&key);
                AdminOutcome::Unregistered
            } else {
                let mut policy = authority
                    .lock()
                    .map_err(|_| ServiceError::AuthorityUnavailable)?;
                match request.operation {
                    AdminOperation::Grant {
                        principal,
                        permissions,
                    } => match policy.issue(principal, permissions) {
                        Ok((grant_id, credential)) => AdminOutcome::Granted {
                            grant_id,
                            credential,
                            expires_in_seconds: GRANT_LIFETIME.as_secs(),
                        },
                        Err(code) => AdminOutcome::Error { code },
                    },
                    AdminOperation::Revoke { grant_id } => match policy.revoke(grant_id) {
                        Ok(()) => AdminOutcome::Revoked,
                        Err(code) => AdminOutcome::Error { code },
                    },
                    AdminOperation::Renew { grant_id } => match policy.renew(grant_id) {
                        Ok(()) => AdminOutcome::Renewed {
                            expires_in_seconds: GRANT_LIFETIME.as_secs(),
                        },
                        Err(code) => AdminOutcome::Error { code },
                    },
                    AdminOperation::ConfigureInfrastructure { .. }
                    | AdminOperation::Infrastructure { .. }
                    | AdminOperation::ConfigureMesh { .. }
                    | AdminOperation::Mesh { .. }
                    | AdminOperation::RegisterOwner { .. }
                    | AdminOperation::UnregisterOwner { .. }
                    | AdminOperation::ConfigureIdentity { .. }
                    | AdminOperation::BeginAttachment { .. }
                    | AdminOperation::AttachmentStatus { .. }
                    | AdminOperation::CancelAttachment { .. } => {
                        unreachable!("handled before authority lock")
                    }
                    AdminOperation::Shutdown => {
                        close = true;
                        AdminOutcome::ShuttingDown
                    }
                }
            }
        };
        timeout(
            WRITE_TIMEOUT,
            write_frame(
                &mut writer,
                &AdminResponse {
                    id: request.id,
                    outcome,
                },
            ),
        )
        .await
        .map_err(|_| ServiceError::Timeout)??;
        if close {
            return Ok(());
        }
    }
}

async fn accept(
    endpoint: &transport::Endpoint,
    authority: SharedAuthority,
    broker: crate::broker::Broker,
    mesh: Arc<tokio::sync::Mutex<nb_mesh::Manager>>,
    infrastructure: Arc<tokio::sync::Mutex<crate::infrastructure::Manager>>,
) -> Result<(), ServiceError> {
    let mut sessions = JoinSet::new();
    loop {
        tokio::select! {
            connection = endpoint.accept(), if sessions.len() < MAX_SESSIONS => {
                let stream = connection?;
                let authority = authority.clone();
                let broker = broker.clone();
                let mesh=mesh.clone();
                let infrastructure=infrastructure.clone();
                sessions.spawn(async move {
                    let _ = authenticated_session(stream, authority, broker,mesh,infrastructure).await;
                });
            },
            Some(_) = sessions.join_next(), if !sessions.is_empty() => {},
        }
    }
}

async fn authenticated_session(
    mut stream: transport::Stream,
    authority: SharedAuthority,
    broker: crate::broker::Broker,
    mesh: Arc<tokio::sync::Mutex<nb_mesh::Manager>>,
    infrastructure: Arc<tokio::sync::Mutex<crate::infrastructure::Manager>>,
) -> Result<(), ServiceError> {
    transport::validate_peer(&stream)?;
    let result = authenticate_and_serve(&mut stream, authority, broker, mesh, infrastructure).await;
    transport::finish_session(&mut stream).await;
    result
}

async fn authenticate_and_serve(
    stream: &mut transport::Stream,
    authority: SharedAuthority,
    broker: crate::broker::Broker,
    mesh: Arc<tokio::sync::Mutex<nb_mesh::Manager>>,
    infrastructure: Arc<tokio::sync::Mutex<crate::infrastructure::Manager>>,
) -> Result<(), ServiceError> {
    let request: Option<Authenticate> = timeout(HANDSHAKE_TIMEOUT, read_frame(stream))
        .await
        .map_err(|_| ServiceError::Timeout)??;
    let Some(request) = request else {
        return Ok(());
    };
    let grant_id = authority
        .lock()
        .map_err(|_| ServiceError::AuthorityUnavailable)?
        .authenticate(&request.credential);
    drop(request);
    let status = if grant_id.is_some() {
        Authentication::Authenticated
    } else {
        Authentication::Rejected
    };
    timeout(WRITE_TIMEOUT, write_frame(stream, &status))
        .await
        .map_err(|_| ServiceError::Timeout)??;
    let Some(grant_id) = grant_id else {
        return Ok(());
    };
    let (reader, writer) = split(stream);
    serve_session(
        reader,
        writer,
        Some((authority, grant_id)),
        Some(broker),
        Some(mesh),
        Some(infrastructure),
    )
    .await
}
