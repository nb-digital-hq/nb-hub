//! Recorrido reproducible de autenticación, permisos y revocación. Sin datos de apps.

use std::{process::Stdio, time::Duration};

use nb_protocol::{
    ErrorCode, Operation, ResultData,
    client::ClientError,
    frame::{read_frame, write_frame},
    host::{
        AdminOperation, AdminOutcome, AdminRequest, AdminResponse, Credential, HostReady,
        Permission,
    },
};
use nb_service::host::connect;
use tokio::{
    process::{ChildStdin, ChildStdout, Command},
    time::timeout,
};

struct Supervisor {
    reader: ChildStdout,
    writer: ChildStdin,
    next_id: u64,
}

impl Supervisor {
    async fn call(&mut self, operation: AdminOperation) -> Result<AdminOutcome, &'static str> {
        let id = self.next_id;
        self.next_id += 1;
        write_frame(&mut self.writer, &AdminRequest { id, operation })
            .await
            .map_err(|_| "CONTROL_WRITE_ERROR")?;
        let response: AdminResponse = read_frame(&mut self.reader)
            .await
            .map_err(|_| "CONTROL_READ_ERROR")?
            .ok_or("CONTROL_CLOSED")?;
        if response.id != id {
            return Err("CONTROL_ID_MISMATCH");
        }
        Ok(response.outcome)
    }

    async fn grant(
        &mut self,
        permissions: Vec<Permission>,
    ) -> Result<(u64, Credential), &'static str> {
        match self
            .call(AdminOperation::Grant {
                principal: "nb.hub.development".into(),
                permissions,
            })
            .await?
        {
            AdminOutcome::Granted {
                grant_id,
                credential,
                ..
            } => Ok((grant_id, credential)),
            _ => Err("GRANT_FAILED"),
        }
    }
}

/// Comprueba autenticación, aislamiento, renovación y revocación con un host real.
///
/// # Errors
///
/// Devuelve códigos estables ante argumentos inválidos, transporte cerrado o rechazo del dominio solicitado.
pub async fn run() -> Result<(), &'static str> {
    let service = std::env::current_exe()
        .map_err(|_| "EXECUTABLE_PATH_ERROR")?
        .with_file_name(format!("nb-service{}", std::env::consts::EXE_SUFFIX));
    let mut command = Command::new(service);
    #[cfg(windows)]
    command.creation_flags(0x0800_0000);
    let mut child = command
        .arg("--host")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit())
        .kill_on_drop(true)
        .spawn()
        .map_err(|_| "HOST_START_ERROR")?;
    let expected_pid = child.id().ok_or("HOST_PID_ERROR")?;
    let mut supervisor = Supervisor {
        reader: child.stdout.take().ok_or("HOST_PIPE_ERROR")?,
        writer: child.stdin.take().ok_or("HOST_PIPE_ERROR")?,
        next_id: 1,
    };
    let exchange = async {
        let ready: HostReady = read_frame(&mut supervisor.reader)
            .await
            .map_err(|_| "HOST_START_ERROR")?
            .ok_or("HOST_CLOSED")?;
        let (_, limited_credential) = supervisor.grant(vec![Permission::Ping]).await?;
        let mut limited = connect(&ready.endpoint, limited_credential, expected_pid)
            .await
            .map_err(|_| "HOST_AUTH_ERROR")?;
        if limited
            .call(Operation::Ping)
            .await
            .map_err(|_| "PING_FAILED")?
            != ResultData::Pong
        {
            return Err("INVALID_PING_RESPONSE");
        }
        if !matches!(
            limited.call(Operation::ListCapabilities).await,
            Err(ClientError::Remote(ErrorCode::PermissionDenied))
        ) {
            return Err("PERMISSION_CHECK_FAILED");
        }
        drop(limited);

        let (grant_id, credential) = supervisor
            .grant(vec![Permission::Ping, Permission::ListCapabilities])
            .await?;
        let mut client = connect(&ready.endpoint, credential.clone(), expected_pid)
            .await
            .map_err(|_| "HOST_AUTH_ERROR")?;
        if !matches!(
            supervisor.call(AdminOperation::Renew { grant_id }).await?,
            AdminOutcome::Renewed {
                expires_in_seconds: 900
            }
        ) {
            return Err("RENEWAL_CHECK_FAILED");
        }
        if client
            .call(Operation::ListCapabilities)
            .await
            .map_err(|_| "CAPABILITIES_FAILED")?
            != (ResultData::Capabilities {
                capabilities: vec![],
            })
        {
            return Err("INVALID_CAPABILITIES_RESPONSE");
        }
        if !matches!(
            supervisor.call(AdminOperation::Revoke { grant_id }).await?,
            AdminOutcome::Revoked
        ) {
            return Err("REVOKE_FAILED");
        }
        if !matches!(
            client.call(Operation::Ping).await,
            Err(ClientError::Remote(ErrorCode::Unauthorized))
        ) {
            return Err("REVOCATION_CHECK_FAILED");
        }
        if !matches!(
            supervisor.call(AdminOperation::Renew { grant_id }).await?,
            AdminOutcome::Error {
                code: nb_protocol::host::AdminError::GrantNotFound
            }
        ) {
            return Err("REVOKED_RENEWAL_ACCEPTED");
        }
        drop(client);
        if connect(&ready.endpoint, credential, expected_pid)
            .await
            .is_ok()
        {
            return Err("REVOKED_CREDENTIAL_ACCEPTED");
        }
        if !matches!(
            supervisor.call(AdminOperation::Shutdown).await?,
            AdminOutcome::ShuttingDown
        ) {
            return Err("HOST_SHUTDOWN_ERROR");
        }
        drop(supervisor);
        if !child.wait().await.map_err(|_| "HOST_WAIT_ERROR")?.success() {
            return Err("HOST_EXIT_ERROR");
        }
        if !nb_service::host::endpoint_is_closed(&ready.endpoint)
            .map_err(|_| "HOST_CLEANUP_ERROR")?
        {
            return Err("HOST_CLEANUP_ERROR");
        }
        Ok(())
    };
    match timeout(Duration::from_secs(15), exchange).await {
        Ok(Ok(())) => {
            println!(
                r#"{{"type":"host_check","transport":"{}","authentication":true,"permissions":true,"renewal":true,"revocation":true}}"#,
                nb_service::host::TRANSPORT_NAME
            );
            Ok(())
        }
        result => {
            // El canal de control ya se cerró al descartar el recorrido. Dar tiempo
            // a la limpieza normal antes de recurrir a terminar el proceso.
            if timeout(Duration::from_secs(1), child.wait()).await.is_err() {
                let _ = child.kill().await;
            }
            match result {
                Ok(Err(error)) => Err(error),
                _ => Err("HOST_CHECK_TIMEOUT"),
            }
        }
    }
}
