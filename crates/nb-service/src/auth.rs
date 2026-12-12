//! Autorizaciones en memoria. Solo el supervisor privado puede emitirlas y revocarlas.

use std::{
    collections::{BTreeMap, BTreeSet},
    time::{Duration, Instant},
};

use nb_protocol::{
    Operation,
    host::{AdminError, Credential, Permission},
};
use sha2::{Digest, Sha256};
use subtle::ConstantTimeEq;
use zeroize::Zeroizing;

/// Vigencia máxima de una concesión temporal sin renovación explícita.
pub const GRANT_LIFETIME: Duration = Duration::from_secs(15 * 60);
/// Límite de concesiones para acotar memoria del host local.
pub const MAX_GRANTS: usize = 128;

struct Grant {
    principal: String,
    digest: [u8; 32],
    permissions: BTreeSet<Permission>,
    expires: Instant,
}

#[derive(Default)]
/// Política en memoria de principales, credenciales digeridas y permisos temporales.
pub struct Authority {
    grants: BTreeMap<u64, Grant>,
    last_id: u64,
}

impl Authority {
    /// Emite una credencial independiente para el principal y los permisos validados.
    ///
    /// # Errors
    ///
    /// Rechaza entradas, permisos, proceso, estado del canal o persistencia que impidan confirmar la operación.
    pub fn issue(
        &mut self,
        principal: String,
        permissions: Vec<Permission>,
    ) -> Result<(u64, Credential), AdminError> {
        self.issue_at(principal, permissions, Instant::now(), GRANT_LIFETIME)
    }

    fn issue_at(
        &mut self,
        principal: String,
        permissions: Vec<Permission>,
        now: Instant,
        lifetime: Duration,
    ) -> Result<(u64, Credential), AdminError> {
        if principal.is_empty()
            || principal.len() > 64
            || !principal
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b".-_".contains(&b))
        {
            return Err(AdminError::InvalidPrincipal);
        }
        let permissions: BTreeSet<_> = permissions.into_iter().collect();
        if permissions.is_empty() {
            return Err(AdminError::InvalidPermissions);
        }
        self.grants.retain(|_, grant| now < grant.expires);
        if self.grants.len() >= MAX_GRANTS || self.last_id >= nb_protocol::MAX_REQUEST_ID {
            return Err(AdminError::GrantLimit);
        }
        let credential = generate_credential()?;
        self.last_id += 1;
        self.grants.insert(
            self.last_id,
            Grant {
                principal,
                digest: Sha256::digest(credential.expose_secret().as_bytes()).into(),
                permissions,
                expires: now + lifetime,
            },
        );
        Ok((self.last_id, credential))
    }

    /// Compara el digest de la credencial y rechaza concesiones caducadas.
    pub fn authenticate(&self, credential: &Credential) -> Option<u64> {
        let candidate: [u8; 32] = Sha256::digest(credential.expose_secret().as_bytes()).into();
        let now = Instant::now();
        self.grants.iter().find_map(|(id, grant)| {
            (bool::from(grant.digest.ct_eq(&candidate)) && now < grant.expires).then_some(*id)
        })
    }

    /// Comprueba el permiso exacto de la operación y el recurso solicitado.
    ///
    /// # Errors
    ///
    /// Rechaza entradas, permisos, proceso, estado del canal o persistencia que impidan confirmar la operación.
    pub fn authorize(
        &self,
        grant_id: u64,
        operation: &Operation,
    ) -> Result<(), nb_protocol::ErrorCode> {
        let grant = self
            .grants
            .get(&grant_id)
            .filter(|grant| Instant::now() < grant.expires)
            .ok_or(nb_protocol::ErrorCode::Unauthorized)?;
        let allowed = match operation {
            Operation::MeshPresence { peer_id } => {
                grant.permissions.contains(&Permission::MeshPresence {
                    peer_id: peer_id.clone(),
                })
            }
            Operation::ResolveModel { model_id } => {
                grant.permissions.contains(&Permission::ResolveModel {
                    model_id: model_id.clone(),
                })
            }
            Operation::EstimateInfrastructure { input } => {
                grant
                    .permissions
                    .contains(&Permission::EstimateInfrastructure {
                        app: input.app.clone(),
                    })
            }
            Operation::Ping => grant.permissions.contains(&Permission::Ping),
            Operation::ListCapabilities => {
                grant.permissions.contains(&Permission::ListCapabilities)
            }
            Operation::ReadResource { key } => grant
                .permissions
                .contains(&Permission::ReadResource(key.clone())),
            Operation::ChangeResource { key, .. } => grant
                .permissions
                .contains(&Permission::ChangeResource(key.clone())),
            Operation::ObserveResource { key, .. } => grant
                .permissions
                .contains(&Permission::ObserveResource(key.clone())),
            Operation::Hello { .. } | Operation::Shutdown => true,
        };
        if allowed {
            Ok(())
        } else {
            Err(nb_protocol::ErrorCode::PermissionDenied)
        }
    }

    /// Consulta el principal asociado a la concesión, sin revelar su credencial.
    pub fn principal(&self, grant_id: u64) -> Option<&str> {
        self.grants
            .get(&grant_id)
            .filter(|grant| Instant::now() < grant.expires)
            .map(|grant| grant.principal.as_str())
    }

    /// Retira una concesión para impedir nuevas operaciones y reconexiones.
    ///
    /// # Errors
    ///
    /// Rechaza entradas, permisos, proceso, estado del canal o persistencia que impidan confirmar la operación.
    pub fn revoke(&mut self, grant_id: u64) -> Result<(), AdminError> {
        self.grants
            .remove(&grant_id)
            .map(|_| ())
            .ok_or(AdminError::GrantNotFound)
    }

    /// Solo el supervisor conserva el consentimiento que permite extender una sesión.
    /// No recrea autorizaciones caducadas ni cambia su identidad o sus permisos.
    ///
    /// # Errors
    ///
    /// Rechaza entradas, permisos, proceso, estado del canal o persistencia que impidan confirmar la operación.
    pub fn renew(&mut self, grant_id: u64) -> Result<(), AdminError> {
        self.renew_at(grant_id, Instant::now())
    }

    fn renew_at(&mut self, grant_id: u64, now: Instant) -> Result<(), AdminError> {
        let grant = self
            .grants
            .get_mut(&grant_id)
            .filter(|grant| now < grant.expires)
            .ok_or(AdminError::GrantNotFound)?;
        grant.expires = now + GRANT_LIFETIME;
        Ok(())
    }
}

///
/// # Errors
///
/// Rechaza entradas, permisos, proceso, estado del canal o persistencia que impidan confirmar la operación.
pub(crate) fn generate_credential() -> Result<Credential, AdminError> {
    let mut bytes = Zeroizing::new([0_u8; 32]);
    getrandom::fill(&mut *bytes).map_err(|_| AdminError::EntropyUnavailable)?;
    let mut text = Zeroizing::new(String::with_capacity(64));
    const HEX: &[u8; 16] = b"0123456789abcdef";
    for &byte in bytes.iter() {
        text.push(HEX[(byte >> 4) as usize] as char);
        text.push(HEX[(byte & 15) as usize] as char);
    }
    // Transferir evita mantener una copia adicional del secreto en texto.
    Credential::from_secret(std::mem::take(&mut *text)).ok_or(AdminError::EntropyUnavailable)
}

#[cfg(test)]
mod tests {
    use super::*;
    use nb_protocol::ErrorCode;

    #[test]
    fn renovar_extiende_la_vigencia_sin_ampliar_permisos_ni_cambiar_identidad() {
        let mut authority = Authority::default();
        let start = Instant::now();
        let (id, credential) = authority
            .issue_at(
                "nb.dev".into(),
                vec![Permission::Ping],
                start,
                GRANT_LIFETIME,
            )
            .unwrap();
        let renewal = start + Duration::from_secs(600);
        authority.renew_at(id, renewal).unwrap();
        assert_eq!(authority.grants[&id].expires, renewal + GRANT_LIFETIME);
        assert_eq!(authority.authenticate(&credential), Some(id));
        assert_eq!(authority.principal(id), Some("nb.dev"));
        assert_eq!(authority.authorize(id, &Operation::Ping), Ok(()));
        assert_eq!(
            authority.authorize(id, &Operation::ListCapabilities),
            Err(ErrorCode::PermissionDenied)
        );
    }

    #[test]
    fn renovar_no_resucita_grants_caducados_revocados_o_desconocidos() {
        let mut authority = Authority::default();
        let start = Instant::now();
        let (id, _) = authority
            .issue_at(
                "nb.dev".into(),
                vec![Permission::Ping],
                start,
                GRANT_LIFETIME,
            )
            .unwrap();
        assert_eq!(
            authority.renew_at(id, start + GRANT_LIFETIME),
            Err(AdminError::GrantNotFound)
        );
        authority.revoke(id).unwrap();
        assert_eq!(
            authority.renew_at(id, start),
            Err(AdminError::GrantNotFound)
        );
        assert_eq!(authority.renew(999), Err(AdminError::GrantNotFound));
    }

    #[test]
    fn el_principal_lo_fija_el_supervisor_y_los_permisos_son_especificos() {
        let mut authority = Authority::default();
        let (id, credential) = authority
            .issue("nb.dev.reader".into(), vec![Permission::Ping])
            .unwrap();
        assert_eq!(authority.authenticate(&credential), Some(id));
        assert_eq!(authority.principal(id), Some("nb.dev.reader"));
        assert_eq!(authority.authorize(id, &Operation::Ping), Ok(()));
        assert_eq!(
            authority.authorize(id, &Operation::ListCapabilities),
            Err(ErrorCode::PermissionDenied)
        );
    }

    #[test]
    fn revocar_impide_autenticar_y_operar_con_el_identificador_anterior() {
        let mut authority = Authority::default();
        let (id, credential) = authority
            .issue("nb.dev".into(), vec![Permission::Ping])
            .unwrap();
        authority.revoke(id).unwrap();
        assert!(authority.authenticate(&credential).is_none());
        assert_eq!(
            authority.authorize(id, &Operation::Ping),
            Err(ErrorCode::Unauthorized)
        );
    }

    #[test]
    fn las_credenciales_caducadas_no_autentican_ni_autorizan() {
        let mut authority = Authority::default();
        let (id, credential) = authority
            .issue_at(
                "nb.dev".into(),
                vec![Permission::Ping],
                Instant::now(),
                Duration::ZERO,
            )
            .unwrap();
        assert!(authority.authenticate(&credential).is_none());
        assert_eq!(
            authority.authorize(id, &Operation::Ping),
            Err(ErrorCode::Unauthorized)
        );
    }

    #[test]
    fn no_se_aceptan_principales_invalidos_o_permisos_vacios() {
        let mut authority = Authority::default();
        for principal in ["", "../Sound", "NB Sound", "nb\nadmin"] {
            assert_eq!(
                authority
                    .issue(principal.into(), vec![Permission::Ping])
                    .unwrap_err(),
                AdminError::InvalidPrincipal
            );
        }
        assert_eq!(
            authority.issue("nb.dev".into(), vec![]).unwrap_err(),
            AdminError::InvalidPermissions
        );
    }

    #[test]
    fn las_autorizaciones_tienen_limite_y_los_ids_no_se_reutilizan() {
        let mut authority = Authority::default();
        for _ in 0..MAX_GRANTS {
            authority
                .issue("nb.dev".into(), vec![Permission::Ping])
                .unwrap();
        }
        assert_eq!(
            authority
                .issue("nb.dev".into(), vec![Permission::Ping])
                .unwrap_err(),
            AdminError::GrantLimit
        );
        authority.revoke(1).unwrap();
        assert_eq!(
            authority
                .issue("nb.dev".into(), vec![Permission::Ping])
                .unwrap()
                .0,
            MAX_GRANTS as u64 + 1
        );
    }

    #[test]
    fn las_credenciales_son_independientes_y_el_debug_no_las_expone() {
        let mut authority = Authority::default();
        let (_, first) = authority
            .issue("nb.dev".into(), vec![Permission::Ping])
            .unwrap();
        let (_, second) = authority
            .issue("nb.dev".into(), vec![Permission::Ping])
            .unwrap();
        assert_ne!(first.expose_secret(), second.expose_secret());
        assert!(!format!("{first:?}").contains(first.expose_secret()));
        assert!(
            authority
                .authenticate(&generate_credential().unwrap())
                .is_none()
        );
    }
}
