//! Controlador del canal administrativo privado, compartido por escritorio y ensayos.
use nb_protocol::{
    frame::{read_frame, write_frame},
    host::{
        AdminOperation, AdminOutcome, AdminRequest, AdminResponse, Credential, HostReady,
        Permission,
    },
};
use std::{path::Path, process::Stdio, time::Duration};
use tokio::{
    process::{Child, ChildStdin, ChildStdout, Command},
    time::timeout,
};

/// Propietario del proceso hijo y del pipe administrativo privado del host.
pub struct Supervisor {
    child: Child,
    writer: ChildStdin,
    reader: ChildStdout,
    endpoint: std::path::PathBuf,
    id: u64,
    usable: bool,
}
impl Supervisor {
    /// Inicia el binario vecino y espera un endpoint anunciado por ese mismo hijo.
    ///
    /// # Errors
    ///
    /// Rechaza entradas, permisos, proceso, estado del canal o persistencia que impidan confirmar la operación.
    pub async fn start(executable: &Path) -> Result<Self, &'static str> {
        let mut command = Command::new(executable);
        #[cfg(windows)]
        command.creation_flags(0x0800_0000);
        let mut child = command
            .arg("--host")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .kill_on_drop(true)
            .spawn()
            .map_err(|_| "HOST_START_FAILED")?;
        let writer = child.stdin.take().ok_or("HOST_PIPE_FAILED")?;
        let mut reader = child.stdout.take().ok_or("HOST_PIPE_FAILED")?;
        let ready: HostReady = timeout(Duration::from_secs(5), read_frame(&mut reader))
            .await
            .map_err(|_| "HOST_START_TIMEOUT")?
            .map_err(|_| "HOST_PROTOCOL_ERROR")?
            .ok_or("HOST_CLOSED")?;
        Ok(Self {
            child,
            writer,
            reader,
            endpoint: ready.endpoint,
            id: 0,
            usable: true,
        })
    }
    /// Consulta el estado del hijo sin confundir una ventana cerrada con un host terminado.
    pub fn is_running(&mut self) -> bool {
        matches!(self.child.try_wait(), Ok(None))
    }
    /// Serializa una petición administrativa y deshabilita el canal si pierde correlación.
    ///
    /// # Errors
    ///
    /// Rechaza canal cerrado, timeout, identificador inesperado o respuesta incompatible con la petición.
    pub async fn call(&mut self, operation: AdminOperation) -> Result<AdminOutcome, &'static str> {
        if !self.usable || self.id >= nb_protocol::MAX_REQUEST_ID {
            return Err("HOST_CHANNEL_CLOSED");
        }
        self.usable = false;
        self.id += 1;
        let id = self.id;
        let response: AdminResponse = timeout(Duration::from_secs(15), async {
            write_frame(&mut self.writer, &AdminRequest { id, operation }).await?;
            read_frame(&mut self.reader).await
        })
        .await
        .map_err(|_| "HOST_ADMIN_TIMEOUT")?
        .map_err(|_| "HOST_PROTOCOL_ERROR")?
        .ok_or("HOST_CLOSED")?;
        if response.id != id {
            return Err("HOST_PROTOCOL_ERROR");
        }
        self.usable = !matches!(response.outcome, AdminOutcome::ShuttingDown);
        Ok(response.outcome)
    }
    /// Emite permisos temporales para el principal del escritorio, sin conceder administración.
    ///
    /// # Errors
    ///
    /// Rechaza entradas, permisos, proceso, estado del canal o persistencia que impidan confirmar la operación.
    pub async fn grant(
        &mut self,
        permissions: Vec<Permission>,
    ) -> Result<(u64, Credential), &'static str> {
        match self
            .call(AdminOperation::Grant {
                principal: "nb.hub.desktop".into(),
                permissions,
            })
            .await?
        {
            AdminOutcome::Granted {
                grant_id,
                credential,
                ..
            } => Ok((grant_id, credential)),
            _ => Err("HOST_GRANT_FAILED"),
        }
    }
    /// Abre una sesión consumidora autenticada contra el PID del hijo supervisado.
    ///
    /// # Errors
    ///
    /// Rechaza versión, autenticación, identidad de proceso o transporte inválidos durante la negociación.
    pub async fn connect(
        &self,
        credential: Credential,
    ) -> Result<crate::host::LocalClient, &'static str> {
        crate::host::connect(
            &self.endpoint,
            credential,
            self.child.id().ok_or("HOST_CLOSED")?,
        )
        .await
        .map_err(|_| "HOST_CONNECT_FAILED")
    }

    /// Renueva la vigencia de una concesión sin ampliar sus permisos.
    ///
    /// # Errors
    ///
    /// Rechaza entradas, permisos, proceso, estado del canal o persistencia que impidan confirmar la operación.
    pub async fn renew(&mut self, grant_id: u64) -> Result<Duration, &'static str> {
        match self.call(AdminOperation::Renew { grant_id }).await? {
            AdminOutcome::Renewed { expires_in_seconds } if expires_in_seconds > 0 => {
                Ok(Duration::from_secs(expires_in_seconds))
            }
            _ => Err("HOST_RENEW_FAILED"),
        }
    }
}
