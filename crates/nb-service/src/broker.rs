//! Registro privado de vínculos comprobados; nunca contiene datos persistentes del dominio.
use nb_capability::port::{Client, Reply};
use nb_protocol::{
    Capability, Operation, ResultData,
    capability::{Epoch, ResourceError, ResourceKey},
    host::{AdminError, Credential},
};
use std::sync::{Arc, Mutex};

#[derive(Clone)]
struct Owner {
    key: ResourceKey,
    session: Epoch,
    credential: Credential,
    pid: u32,
}
#[derive(Clone, Default)]
/// Registro de recursos que conserva la autoridad de cada aplicación propietaria.
pub struct Broker {
    owners: Arc<Mutex<Vec<Owner>>>,
}

impl Broker {
    /// Incorpora un propietario solo después de verificar sesión, proceso y recurso.
    ///
    /// # Errors
    ///
    /// Rechaza entradas, permisos, proceso, estado del canal o persistencia que impidan confirmar la operación.
    pub async fn register(
        &self,
        key: ResourceKey,
        session: Epoch,
        credential: Credential,
        pid: u32,
    ) -> Result<(), AdminError> {
        let (_, snapshot) = Client::connect(&session, credential.clone(), pid)
            .await
            .map_err(|_| AdminError::OwnerUnavailable)?;
        if snapshot.key != key {
            return Err(AdminError::OwnerMismatch);
        }
        let mut owners = self
            .owners
            .lock()
            .map_err(|_| AdminError::OwnerUnavailable)?;
        owners.retain(|owner| owner.key != key);
        if owners.len() >= 16 {
            return Err(AdminError::OwnerLimit);
        }
        owners.push(Owner {
            key,
            session,
            credential,
            pid,
        });
        Ok(())
    }
    /// Retira el propietario y cierra su disponibilidad sin confirmar cambios pendientes.
    pub fn unregister(&self, key: &ResourceKey) {
        if let Ok(mut owners) = self.owners.lock() {
            owners.retain(|owner| &owner.key != key);
        }
    }
    /// Filtra capacidades reales por los permisos del principal consultante.
    pub fn catalog(&self, authority: &crate::auth::Authority, grant: u64) -> Vec<Capability> {
        let Ok(owners) = self.owners.lock() else {
            return vec![];
        };
        owners
            .iter()
            .filter(|owner| {
                authority
                    .authorize(
                        grant,
                        &Operation::ReadResource {
                            key: owner.key.clone(),
                        },
                    )
                    .is_ok()
            })
            .map(|owner| Capability {
                app_id: String::from(owner.key.app_id.clone()),
                capability_id: String::from(owner.key.capability_id.clone()),
                version: owner.key.major_version.get(),
                resource: owner.key.clone(),
            })
            .collect()
    }
    /// Encamina una operación al propietario y conserva sus resultados y revisiones.
    ///
    /// # Errors
    ///
    /// Rechaza entradas, permisos, proceso, estado del canal o persistencia que impidan confirmar la operación.
    pub async fn dispatch(&self, operation: Operation) -> ResultData {
        let key = match &operation {
            Operation::ReadResource { key }
            | Operation::ChangeResource { key, .. }
            | Operation::ObserveResource { key, .. } => key,
            _ => return failure(ResourceError::InvalidInput),
        };
        let owner = self
            .owners
            .lock()
            .ok()
            .and_then(|owners| owners.iter().find(|owner| &owner.key == key).cloned());
        let Some(owner) = owner else {
            return failure(ResourceError::Unavailable);
        };
        let Ok((mut client, snapshot)) =
            Client::connect(&owner.session, owner.credential, owner.pid).await
        else {
            return failure(ResourceError::Unavailable);
        };
        if snapshot.key != owner.key {
            return failure(ResourceError::OwnerContractViolation);
        }
        let changing = matches!(operation, Operation::ChangeResource { .. });
        let reply = match operation {
            Operation::ReadResource { .. } => return ResultData::ResourceSnapshot(snapshot),
            Operation::ChangeResource {
                expected, command, ..
            } => client.change(expected, command).await,
            Operation::ObserveResource { after, wait_ms, .. } => {
                client.observe(after, wait_ms).await
            }
            _ => return failure(ResourceError::InvalidInput),
        };
        match reply {
            Ok(Reply::Snapshot(s)) if s.key == owner.key => ResultData::ResourceSnapshot(s),
            Ok(Reply::Change(result)) => {
                use nb_protocol::capability::ChangeResult::*;
                let (Applied(s) | Unchanged(s) | Conflict(s)) = &result;
                if s.key != owner.key {
                    return failure(ResourceError::OwnerContractViolation);
                }
                ResultData::ResourceChange(result)
            }
            Ok(Reply::NoChange) => ResultData::ResourceNoChange,
            Ok(Reply::Error(code)) => failure(code),
            Err(_) => failure(if changing {
                ResourceError::ResultUnknown
            } else {
                ResourceError::Unavailable
            }),
            _ => failure(ResourceError::OwnerContractViolation),
        }
    }
}
fn failure(code: ResourceError) -> ResultData {
    ResultData::ResourceFailure { code }
}
