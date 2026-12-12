//! Control privado por stdin; ningún secreto se acepta en argv ni se imprime en stdout.
use nb_protocol::{
    attachment::PrivatePath,
    host::{AdminOperation, AdminOutcome},
    infrastructure::{Command, Reply},
};
use nb_service::supervisor::Supervisor;
use std::{ffi::OsString, path::PathBuf, time::Duration};
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use zeroize::Zeroizing;
/// Opera recursos locales por stdin sin imprimir frases ni aceptar secretos por argv.
///
/// # Errors
///
/// Devuelve códigos estables ante argumentos inválidos, transporte cerrado o rechazo del dominio solicitado.
pub async fn run(args: Vec<OsString>) -> Result<(), &'static str> {
    if args.len() != 2 || args[0] != "node" {
        return Err("USAGE: nbctl infrastructure node <private-directory>");
    }
    let executable = std::env::current_exe()
        .map_err(|_| "EXECUTABLE_PATH_ERROR")?
        .with_file_name(format!("nb-service{}", std::env::consts::EXE_SUFFIX));
    let mut host = Supervisor::start(&executable).await?;
    let result = async {
        if !matches!(
            host.call(AdminOperation::ConfigureInfrastructure {
                directory: PrivatePath::new(PathBuf::from(&args[1]))
            })
            .await?,
            AdminOutcome::InfrastructureConfigured
        ) {
            return Err("INFRA_CONFIGURE_FAILED");
        }
        let mut reader = BufReader::new(tokio::io::stdin());
        let mut output = tokio::io::stdout();
        output
            .write_all(b"{\"ready\":true}\n")
            .await
            .map_err(|_| "INFRA_CONTROL_CLOSED")?;
        output.flush().await.map_err(|_| "INFRA_CONTROL_CLOSED")?;
        loop {
            let mut line = Zeroizing::new(String::new());
            let n = (&mut reader)
                .take(65537)
                .read_line(&mut line)
                .await
                .map_err(|_| "INFRA_CONTROL_CLOSED")?;
            if n == 0 {
                break;
            }
            if n > 65536 {
                return Err("INFRA_INPUT_TOO_LARGE");
            }
            let reply = match serde_json::from_str::<Command>(&line) {
                // Generación es posible en la UI privada; CLI nunca imprime frases. Se importa
                // una llave desde stdin y se confirma de nuevo, o se carga del llavero.
                Ok(Command::BackupGenerate { .. } | Command::BackupReveal) => Reply::Error {
                    code: "INFRA_SECRET_DISPLAY_UI_ONLY".into(),
                },
                Ok(command) => match host
                    .call(AdminOperation::Infrastructure { command })
                    .await?
                {
                    AdminOutcome::Infrastructure(r) => r,
                    _ => return Err("INFRA_PROTOCOL_ERROR"),
                },
                Err(_) => Reply::Error {
                    code: "INFRA_INVALID_INPUT".into(),
                },
            };
            let bytes = serde_json::to_vec(&reply).map_err(|_| "SERIALIZATION_ERROR")?;
            output
                .write_all(&bytes)
                .await
                .map_err(|_| "INFRA_CONTROL_CLOSED")?;
            output
                .write_all(b"\n")
                .await
                .map_err(|_| "INFRA_CONTROL_CLOSED")?;
            output.flush().await.map_err(|_| "INFRA_CONTROL_CLOSED")?;
        }
        Ok(())
    }
    .await;
    let _ = host.call(AdminOperation::Shutdown).await;
    let deadline = tokio::time::Instant::now() + Duration::from_secs(8);
    while host.is_running() {
        if tokio::time::Instant::now() > deadline {
            return Err("INFRA_SHUTDOWN_FAILED");
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    result
}
