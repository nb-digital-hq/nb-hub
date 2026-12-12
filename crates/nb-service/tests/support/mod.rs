//! Ensayos aislados de nb-service; las respuestas de fixtures no se anuncian como capacidades reales.

use nb_protocol::{
    frame::{read_frame, write_frame},
    host::{
        AdminOperation, AdminOutcome, AdminRequest, AdminResponse, Credential, HostReady,
        Permission,
    },
};
use std::{path::PathBuf, process::Stdio};
use tokio::process::{Child, ChildStdin, ChildStdout, Command};
/// Proceso de servicio real con pipes privados para pruebas de integración.
pub struct Host {
    pub child: Child,
    pub writer: Option<ChildStdin>,
    pub reader: ChildStdout,
    pub endpoint: PathBuf,
    pub next_id: u64,
}

impl Host {
    /// Inicia el binario del ensayo y espera el anuncio real de su endpoint.
    ///
    /// # Panics
    ///
    /// El ensayo falla si su fixture o una respuesta real incumplen las invariantes comprobadas.
    pub async fn start() -> Self {
        let mut child = Command::new(env!("CARGO_BIN_EXE_nb-service"))
            .arg("--host")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(true)
            .spawn()
            .unwrap();
        let writer = child.stdin.take();
        let mut reader = child.stdout.take().unwrap();
        let ready: HostReady = read_frame(&mut reader).await.unwrap().unwrap();
        Self {
            child,
            writer,
            reader,
            endpoint: ready.endpoint,
            next_id: 1,
        }
    }

    /// Envía una petición privada y comprueba correlación de su respuesta.
    ///
    /// # Panics
    ///
    /// El ensayo falla si su fixture o una respuesta real incumplen las invariantes comprobadas.
    pub async fn call(&mut self, operation: AdminOperation) -> AdminOutcome {
        let id = self.next_id;
        self.next_id += 1;
        write_frame(
            self.writer.as_mut().unwrap(),
            &AdminRequest { id, operation },
        )
        .await
        .unwrap();
        let response: AdminResponse = read_frame(&mut self.reader).await.unwrap().unwrap();
        assert_eq!(response.id, id);
        response.outcome
    }

    /// Emite una concesión de ensayo sin atribuirla a una app real.
    ///
    /// # Panics
    ///
    /// El ensayo falla si su fixture o una respuesta real incumplen las invariantes comprobadas.
    pub async fn grant(&mut self, permissions: Vec<Permission>) -> (u64, Credential) {
        match self
            .call(AdminOperation::Grant {
                principal: "nb.test".into(),
                permissions,
            })
            .await
        {
            AdminOutcome::Granted {
                grant_id,
                credential,
                expires_in_seconds,
            } => {
                assert_eq!(expires_in_seconds, 900);
                (grant_id, credential)
            }
            other => panic!("respuesta inesperada: {other:?}"),
        }
    }

    /// Espera salida correcta y comprueba que el endpoint no queda huérfano.
    ///
    /// # Panics
    ///
    /// El ensayo falla si su fixture o una respuesta real incumplen las invariantes comprobadas.
    pub async fn stop(mut self) {
        assert!(matches!(
            self.call(AdminOperation::Shutdown).await,
            AdminOutcome::ShuttingDown
        ));
        drop(self.writer.take());
        assert!(self.child.wait().await.unwrap().success());
        assert!(nb_service::host::endpoint_is_closed(&self.endpoint).unwrap());
        #[cfg(unix)]
        assert!(!self.endpoint.parent().unwrap().exists());
    }
}
