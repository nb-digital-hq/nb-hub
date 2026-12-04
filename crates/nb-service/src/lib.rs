//! Host supervisado. Mesh abre red únicamente mediante habilitación explícita; no accede a datos de otras apps.

mod attachment;
/// Coordinación del host residente y sus permisos; la autoridad de dominio sigue en cada app. Módulo auth.
pub mod auth;
/// Coordinación del host residente y sus permisos; la autoridad de dominio sigue en cada app. Módulo broker.
pub mod broker;
#[cfg(any(unix, windows))]
/// Coordinación del host residente y sus permisos; la autoridad de dominio sigue en cada app. Módulo host.
pub mod host;
/// Coordinación del host residente y sus permisos; la autoridad de dominio sigue en cada app. Módulo infrastructure.
pub mod infrastructure;
#[cfg(any(unix, windows))]
/// Coordinación del host residente y sus permisos; la autoridad de dominio sigue en cada app. Módulo supervisor.
pub mod supervisor;

use std::time::Duration;

use nb_protocol::{
    Outcome, Request, Response, Session, Transition,
    frame::{FrameError, read_frame, write_frame},
};
use thiserror::Error;
use tokio::{
    io::{AsyncRead, AsyncWrite},
    time::timeout,
};

/// Plazo de negociación que limita conexiones locales incompletas.
pub const HANDSHAKE_TIMEOUT: Duration = Duration::from_secs(5);
/// Límite de inactividad de una sesión consumidora, distinto de la residencia del host.
pub const IDLE_TIMEOUT: Duration = Duration::from_secs(60);
/// Límite de salida que evita inmovilizar el host por un lector detenido.
pub const WRITE_TIMEOUT: Duration = Duration::from_secs(5);

#[derive(Debug, Error)]
/// Fallos del servicio expresados sin contenido privado ni credenciales.
pub enum ServiceError {
    #[error(transparent)]
    Transport(#[from] nb_protocol::local::LocalError),
    #[error(transparent)]
    Frame(#[from] FrameError),
    #[error("SESSION_TIMEOUT")]
    Timeout,
    #[error("HOST_IO_ERROR")]
    HostIo(#[source] std::io::Error),
    #[error("LOCAL_ACCESS_DENIED")]
    AccessDenied,
    #[error("AUTHORITY_UNAVAILABLE")]
    AuthorityUnavailable,
    #[error("ENTROPY_UNAVAILABLE")]
    EntropyUnavailable,
}

/// Política compartida entre el control privado y las sesiones consumidoras.
pub type SharedAuthority = std::sync::Arc<std::sync::Mutex<auth::Authority>>;

/// Atiende una sesión privada de desarrollo sin registrar proveedores supuestos.
///
/// # Errors
///
/// Rechaza entradas, permisos, proceso, estado del canal o persistencia que impidan confirmar la operación.
pub async fn serve<R, W>(reader: R, writer: W) -> Result<(), ServiceError>
where
    R: AsyncRead + Unpin,
    W: AsyncWrite + Unpin,
{
    serve_session(reader, writer, None, None, None, None).await
}

/// Aplica negociación y permisos antes y después de despachar al dominio correspondiente.
///
/// # Errors
///
/// Rechaza entradas, permisos, proceso, estado del canal o persistencia que impidan confirmar la operación.
pub(crate) async fn serve_session<R, W>(
    mut reader: R,
    mut writer: W,
    authorization: Option<(SharedAuthority, u64)>,
    broker: Option<broker::Broker>,
    mesh: Option<std::sync::Arc<tokio::sync::Mutex<nb_mesh::Manager>>>,
    infrastructure: Option<std::sync::Arc<tokio::sync::Mutex<crate::infrastructure::Manager>>>,
) -> Result<(), ServiceError>
where
    R: AsyncRead + Unpin,
    W: AsyncWrite + Unpin,
{
    let mut session = Session::default();
    let mut deadline = HANDSHAKE_TIMEOUT;
    loop {
        let request: Option<Request> = timeout(deadline, read_frame(&mut reader))
            .await
            .map_err(|_| ServiceError::Timeout)??;
        let Some(request) = request else {
            return Ok(());
        };
        let denied = if let Some((authority, grant_id)) = &authorization {
            authority
                .lock()
                .map_err(|_| ServiceError::AuthorityUnavailable)?
                .authorize(*grant_id, &request.operation)
                .err()
        } else {
            None
        };
        let operation = request.operation.clone();
        let mut transition = if let Some(code) = denied {
            Transition {
                response: Response {
                    id: request.id,
                    outcome: Outcome::Error(code),
                },
                close: true,
            }
        } else {
            session.handle(request)
        };
        if !transition.close
            && matches!(transition.response.outcome, Outcome::Ok(_))
            && let (Some(broker), Some((authority, grant))) = (&broker, &authorization)
        {
            match &operation {
                nb_protocol::Operation::ResolveModel { model_id } => {
                    transition.response.outcome =
                        Outcome::Ok(if let Some(manager) = &infrastructure {
                            let resolved = {
                                let manager = manager.clone();
                                let id = model_id.clone();
                                tokio::task::spawn_blocking(move || {
                                    manager.blocking_lock().resolve(&id)
                                })
                                .await
                                .map_err(|_| ServiceError::AuthorityUnavailable)?
                            };
                            match resolved {
                                Ok(reference) => nb_protocol::ResultData::ModelReference(reference),
                                Err(_) => nb_protocol::ResultData::InfrastructureUnavailable,
                            }
                        } else {
                            nb_protocol::ResultData::InfrastructureUnavailable
                        });
                }
                nb_protocol::Operation::EstimateInfrastructure { input } => {
                    transition.response.outcome = Outcome::Ok(match nb_ports::estimate(input) {
                        Ok(e) => nb_protocol::ResultData::InfrastructureEstimate(e),
                        Err(_) => nb_protocol::ResultData::InfrastructureUnavailable,
                    });
                }
                nb_protocol::Operation::MeshPresence { peer_id } => {
                    transition.response.outcome = Outcome::Ok(if let Some(mesh) = &mesh {
                        match mesh.lock().await.presence(peer_id) {
                            Ok(peer) => nb_protocol::ResultData::MeshPresence(peer),
                            Err(_) => nb_protocol::ResultData::MeshUnavailable,
                        }
                    } else {
                        nb_protocol::ResultData::MeshUnavailable
                    });
                }
                nb_protocol::Operation::ListCapabilities => {
                    let capabilities = broker.catalog(
                        &*authority
                            .lock()
                            .map_err(|_| ServiceError::AuthorityUnavailable)?,
                        *grant,
                    );
                    transition.response.outcome =
                        Outcome::Ok(nb_protocol::ResultData::Capabilities { capabilities });
                }
                nb_protocol::Operation::ReadResource { .. }
                | nb_protocol::Operation::ChangeResource { .. }
                | nb_protocol::Operation::ObserveResource { .. } => {
                    transition.response.outcome =
                        Outcome::Ok(broker.dispatch(operation.clone()).await);
                }
                _ => {}
            }
            if let Err(code) = authority
                .lock()
                .map_err(|_| ServiceError::AuthorityUnavailable)?
                .authorize(*grant, &operation)
            {
                transition.response.outcome = Outcome::Error(code);
                transition.close = true;
            }
        }
        timeout(
            WRITE_TIMEOUT,
            write_frame(&mut writer, &transition.response),
        )
        .await
        .map_err(|_| ServiceError::Timeout)??;
        if transition.close {
            return Ok(());
        }
        deadline = IDLE_TIMEOUT;
    }
}
