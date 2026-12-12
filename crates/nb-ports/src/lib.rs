//! Puertos de infraestructura; no contiene servidores, precios ni conectores remotos.
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use zeroize::Zeroizing;
#[derive(Debug, thiserror::Error)]
/// Rechazos locales de formato, consentimiento, límites o conector ausente.
pub enum Error {
    #[error("PORT_TOKEN_FORMAT_INVALID")]
    Token,
    #[error("PORT_ESTIMATE_INVALID")]
    Estimate,
    #[error("PORT_ESTIMATE_REQUIRED")]
    EstimateRequired,
    #[error("PORT_REMOTE_NOT_CONFIGURED")]
    RemoteNotConfigured,
    #[error("PORT_STORAGE_FAILED")]
    Storage,
    #[error("PORT_QUEUE_LIMIT")]
    QueueLimit,
}
/// Resultado de los puertos opcionales; no representa un saldo ni una respuesta remota supuesta.
pub type Result<T> = std::result::Result<T, Error>;
/// Token anónimo con memoria borrable y representación redaccionada.
pub struct AnonymousToken(Zeroizing<String>);
impl std::fmt::Debug for AnonymousToken {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("AnonymousToken([REDACTED])")
    }
}
impl AnonymousToken {
    /// Comprueba solo la sintaxis local de 16 dígitos; no autentica un servicio remoto.
    ///
    /// # Errors
    ///
    /// Rechaza entradas que no satisfacen el formato y las restricciones del tipo.
    pub fn parse(text: &str) -> Result<Self> {
        if text.len() != 16
            || !text.bytes().all(|b| b.is_ascii_digit())
            || text.bytes().all(|b| b == b'0')
        {
            return Err(Error::Token);
        }
        Ok(Self(Zeroizing::new(text.into())))
    }
    /// Entrega el token únicamente al uso explícito de custodia o conector autorizado.
    pub fn secret(&self) -> &str {
        &self.0
    }
}
pub use nb_protocol::infrastructure::{Estimate, EstimateInput as Input, Queued, Service};
/// Calcula bytes, tramo y recomendación a partir de parámetros locales deterministas.
///
/// # Errors
///
/// Rechaza formato, estimación, consentimiento o límites inválidos; toda ejecución remota sigue desconectada.
pub fn estimate(input: &Input) -> Result<Estimate> {
    if !matches!(
        input.app.as_str(),
        "nb.hub"
            | "nb.sound"
            | "nb.books"
            | "nb.selfcare"
            | "nb.capital"
            | "nb.vault"
            | "nb.memory"
    ) || input.bytes == 0
        || input.bytes > 1_000_000_000_000
    {
        return Err(Error::Estimate);
    }
    let fixed = if input.service == Service::Cloud {
        Some(
            [10, 100, 1000]
                .into_iter()
                .find(|gb| input.bytes <= gb * 1_000_000_000)
                .ok_or(Error::Estimate)?,
        )
    } else {
        None
    };
    Ok(Estimate {
        schema: 1,
        id: format!(
            "{:x}",
            Sha256::digest(serde_json::to_vec(input).map_err(|_| Error::Estimate)?)
        ),
        app: input.app.clone(),
        service: input.service.clone(),
        bytes: input.bytes,
        fixed_gb_tier: fixed,
        offload_recommended: input.service == Service::Cloud
            && input.bytes > input.local_free_bytes.saturating_sub(1_000_000_000),
        remote_configured: false,
    })
}
/// Solo ciphertext verificable entra al puerto Cloud; la implementación remota futura
/// deberá cumplir este contrato. La versión 1.0 no incluye ningún implementador remoto operativo.
pub trait CloudPort {
    /// Entrega únicamente ciphertext ya verificado para almacenamiento opcional.
    ///
    /// # Errors
    ///
    /// El implementador desconectado devuelve siempre `Error::RemoteNotConfigured`.
    fn upload_ciphertext(&self, estimate: &Estimate, ciphertext: std::fs::File) -> Result<()>;
}
/// Puerto de procesamiento efímero con entrada explícita, caducidad y recogida de resultado.
///
/// # Ejemplo
///
/// ```
/// use nb_ports::{Disconnected, TurboPort, Error};
/// assert!(matches!(Disconnected.cancel("nb.hub", "job"), Err(Error::RemoteNotConfigured)));
/// ```
pub trait TurboPort {
    /// Entrega una entrada explícita con caducidad y consentimiento, sin retención autorizada.
    ///
    /// # Errors
    ///
    /// El implementador desconectado devuelve siempre `Error::RemoteNotConfigured`.
    fn submit_ephemeral(
        &self,
        estimate: &Estimate,
        task: &nb_protocol::infrastructure::EphemeralTask,
        input: std::fs::File,
        consent: bool,
    ) -> Result<String>;
    /// Recoge el resultado del job propio en el destino autorizado.
    ///
    /// # Errors
    ///
    /// El implementador desconectado devuelve siempre `Error::RemoteNotConfigured`.
    fn take_result(&self, app: &str, job_id: &str, destination: std::fs::File) -> Result<()>;
    /// Solicita cancelar el job remoto del ámbito indicado.
    ///
    /// # Errors
    ///
    /// El implementador desconectado devuelve siempre `Error::RemoteNotConfigured`.
    fn cancel(&self, app: &str, job_id: &str) -> Result<()>;
}
/// Implementador que rechaza cualquier operación remota mientras no haya un conector configurado.
pub struct Disconnected;
impl CloudPort for Disconnected {
    fn upload_ciphertext(&self, _: &Estimate, _: std::fs::File) -> Result<()> {
        Err(Error::RemoteNotConfigured)
    }
}
impl TurboPort for Disconnected {
    fn submit_ephemeral(
        &self,
        _: &Estimate,
        _: &nb_protocol::infrastructure::EphemeralTask,
        _: std::fs::File,
        _: bool,
    ) -> Result<String> {
        Err(Error::RemoteNotConfigured)
    }
    fn take_result(&self, _: &str, _: &str, _: std::fs::File) -> Result<()> {
        Err(Error::RemoteNotConfigured)
    }
    fn cancel(&self, _: &str, _: &str) -> Result<()> {
        Err(Error::RemoteNotConfigured)
    }
}
#[derive(Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
/// Pendientes locales sin payload ni credenciales; nunca equivalen a trabajos enviados.
pub struct Queue {
    pub jobs: Vec<Queued>,
}
impl Queue {
    ///
    /// # Errors
    ///
    /// Rechaza formato, estimación, consentimiento o límites inválidos; toda ejecución remota sigue desconectada.
    pub fn enqueue(
        &mut self,
        request: &Input,
        accepted_estimate: &str,
        consent: bool,
    ) -> Result<Queued> {
        let e = estimate(request)?;
        if !consent || e.id != accepted_estimate {
            return Err(Error::EstimateRequired);
        }
        if self.jobs.len() >= 32 {
            return Err(Error::QueueLimit);
        }
        let mut random = [0; 16];
        getrandom::fill(&mut random).map_err(|_| Error::Storage)?;
        let job = Queued {
            id: random.iter().map(|b| format!("{b:02x}")).collect(),
            estimate: e,
            state: "pending_local".into(),
        };
        self.jobs.push(job.clone());
        Ok(job)
    }
    /// Retira únicamente el pendiente local identificado.
    pub fn remove(&mut self, id: &str) {
        self.jobs.retain(|j| j.id != id);
    }
    ///
    /// # Errors
    ///
    /// Rechaza formato, estimación, consentimiento o límites inválidos; toda ejecución remota sigue desconectada.
    pub fn execute(&self, _: &str) -> Result<()> {
        Err(Error::RemoteNotConfigured)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn formato_estimacion_obligatoria_y_puertos_desconectados() {
        assert!(AnonymousToken::parse("0123456789012345").is_ok());
        for s in [
            "",
            "0000000000000000",
            "1234 5678 9012 3456",
            "012345678901234x",
        ] {
            assert!(AnonymousToken::parse(s).is_err())
        }
        let input = Input {
            app: "nb.books".into(),
            service: Service::Cloud,
            bytes: 10_000_000_001,
            local_free_bytes: 0,
        };
        let e = estimate(&input).unwrap();
        assert_eq!(e, estimate(&input).unwrap());
        assert_eq!(e.fixed_gb_tier, Some(100));
        assert!(e.offload_recommended);
        assert!(!e.remote_configured);
        let mut q = Queue::default();
        assert!(q.enqueue(&input, "wrong", true).is_err());
        let j = q.enqueue(&input, &e.id, true).unwrap();
        assert!(matches!(q.execute(&j.id), Err(Error::RemoteNotConfigured)));
        q.remove(&j.id);
        assert!(q.jobs.is_empty());
        let task = nb_protocol::infrastructure::EphemeralTask {
            schema: 1,
            app: input.app.clone(),
            operation: "test.only".into(),
            request_id: "test".into(),
            expires_at: 1,
            max_output_bytes: 1024,
        };
        assert!(
            Disconnected
                .submit_ephemeral(&e, &task, tempfile::tempfile().unwrap(), true)
                .is_err()
        );
        assert!(
            Disconnected
                .take_result(&task.app, "test", tempfile::tempfile().unwrap())
                .is_err()
        );
        assert!(Disconnected.cancel(&task.app, "test").is_err());
    }
}
