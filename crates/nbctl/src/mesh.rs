//! Control explícito de un host propio. Invitaciones entran por stdin, nunca por argumentos.
use nb_protocol::{
    attachment::PrivatePath,
    host::{AdminOperation, AdminOutcome},
    mesh::{MeshCommand, MeshReply},
};
use nb_service::supervisor::Supervisor;
use std::{
    ffi::OsString,
    path::{Path, PathBuf},
    time::Duration,
};
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
async fn shutdown(host: &mut Supervisor) -> Result<(), &'static str> {
    let _ = host.call(AdminOperation::Shutdown).await;
    let deadline = tokio::time::Instant::now() + Duration::from_secs(5);
    while host.is_running() {
        if tokio::time::Instant::now() >= deadline {
            return Err("MESH_HOST_SHUTDOWN_FAILED");
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    Ok(())
}
/// Opera un nodo propio por stdin; las invitaciones nunca se reciben por argv.
///
/// # Errors
///
/// Devuelve códigos estables ante argumentos inválidos, transporte cerrado o rechazo del dominio solicitado.
pub async fn run(args: Vec<OsString>) -> Result<(), &'static str> {
    if args.len() != 2 {
        return Err("USAGE: nbctl mesh <node|status> <profile-directory>");
    }
    let operation = args[0].to_str().ok_or("MESH_INVALID_INPUT")?;
    let root = PathBuf::from(&args[1]);
    #[cfg(debug_assertions)]
    if operation == "test-cleanup" {
        return nb_mesh::cleanup_test_identity(&root).map_err(|_| "MESH_TEST_CLEANUP_FAILED");
    }
    if !["node", "status"].contains(&operation) {
        return Err("USAGE: nbctl mesh <node|status> <profile-directory>");
    }
    let executable = std::env::current_exe()
        .map_err(|_| "EXECUTABLE_PATH_ERROR")?
        .with_file_name(format!("nb-service{}", std::env::consts::EXE_SUFFIX));
    let mut host = Supervisor::start(Path::new(&executable)).await?;
    if !matches!(
        host.call(AdminOperation::ConfigureMesh {
            directory: PrivatePath::new(root)
        })
        .await?,
        AdminOutcome::MeshConfigured
    ) {
        return Err("MESH_CONFIGURE_FAILED");
    }
    let result = if operation == "status" {
        match host
            .call(AdminOperation::Mesh {
                command: MeshCommand::Status,
            })
            .await?
        {
            AdminOutcome::Mesh(reply) => {
                println!(
                    "{}",
                    serde_json::to_string(&reply).map_err(|_| "SERIALIZATION_ERROR")?
                );
                Ok(())
            }
            _ => Err("MESH_PROTOCOL_ERROR"),
        }
    } else {
        let mut input = BufReader::new(tokio::io::stdin());
        let mut output = tokio::io::stdout();
        output
            .write_all(b"{\"ready\":true}\n")
            .await
            .map_err(|_| "MESH_CONTROL_CLOSED")?;
        output.flush().await.map_err(|_| "MESH_CONTROL_CLOSED")?;
        loop {
            let mut line = String::new();
            let read = (&mut input)
                .take(65537)
                .read_line(&mut line)
                .await
                .map_err(|_| "MESH_CONTROL_CLOSED")?;
            if read == 0 {
                break;
            }
            if read > 65536 {
                return Err("MESH_INPUT_TOO_LARGE");
            }
            let reply = match serde_json::from_str::<MeshCommand>(&line) {
                Ok(command) => match host.call(AdminOperation::Mesh { command }).await? {
                    AdminOutcome::Mesh(reply) => reply,
                    _ => return Err("MESH_PROTOCOL_ERROR"),
                },
                Err(_) => MeshReply::Error {
                    code: "MESH_INVALID_INPUT".into(),
                },
            };
            let text = serde_json::to_vec(&reply).map_err(|_| "SERIALIZATION_ERROR")?;
            output
                .write_all(&text)
                .await
                .map_err(|_| "MESH_CONTROL_CLOSED")?;
            output
                .write_all(b"\n")
                .await
                .map_err(|_| "MESH_CONTROL_CLOSED")?;
            output.flush().await.map_err(|_| "MESH_CONTROL_CLOSED")?;
        }
        Ok(())
    };
    shutdown(&mut host).await?;
    result
}
