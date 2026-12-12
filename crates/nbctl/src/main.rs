//! Desarrollo: host local, propietario Sound aislado y preparación de paquetes.

#[cfg(any(unix, windows))]
mod sound_check;

#[cfg(any(unix, windows))]
mod host_check;

mod catalog_options;
mod catalogs;
mod hub_release;
mod infrastructure;
mod installations;
mod mesh;
mod packages;

use std::{
    path::PathBuf,
    process::{ExitCode, Stdio},
    time::Duration,
};

use nb_protocol::{Operation, ResultData, client::Client};
use tokio::{process::Command, time::timeout};

#[tokio::main(flavor = "current_thread")]
async fn main() -> ExitCode {
    match run().await {
        Ok(()) => ExitCode::SUCCESS,
        Err(code) => {
            eprintln!("{code}");
            ExitCode::FAILURE
        }
    }
}

async fn run() -> Result<(), &'static str> {
    let mut args = std::env::args_os().skip(1);
    let command = args.next();
    if command.as_deref().and_then(|a| a.to_str()) == Some("infrastructure") {
        return infrastructure::run(args.collect()).await;
    }
    if command.as_deref().and_then(|a| a.to_str()) == Some("mesh") {
        return mesh::run(args.collect()).await;
    }
    if command.as_deref().and_then(|a| a.to_str()) == Some("hub-release") {
        return hub_release::run(args.collect());
    }
    if command.as_deref().and_then(|a| a.to_str()) == Some("catalogs") {
        return catalogs::run(args.collect()).await;
    }
    if command.as_deref().and_then(|a| a.to_str()) == Some("installations") {
        return installations::run(args.collect());
    }
    if command.as_deref().and_then(|a| a.to_str()) == Some("packages") {
        return packages::run(args.collect()).await;
    }
    if command.as_deref().and_then(|a| a.to_str()) == Some("host-check") {
        if args.next().is_some() {
            return Err("USAGE: nbctl host-check");
        }
        #[cfg(any(unix, windows))]
        {
            return host_check::run().await;
        }
        #[cfg(not(any(unix, windows)))]
        {
            return Err("PERSISTENT_HOST_UNSUPPORTED");
        }
    }
    if command.as_deref().and_then(|a| a.to_str()) == Some("sound-check") {
        let binary = args
            .next()
            .ok_or("USAGE: nbctl sound-check <binary> [--ui]")?;
        let ui = match args.next() {
            None => false,
            Some(flag) if flag == "--ui" => true,
            _ => return Err("USAGE: nbctl sound-check <binary> [--ui]"),
        };
        if args.next().is_some() {
            return Err("USAGE: nbctl sound-check <binary> [--ui]");
        }
        #[cfg(any(unix, windows))]
        {
            return sound_check::run(std::path::Path::new(&binary), ui).await;
        }
        #[cfg(not(any(unix, windows)))]
        {
            return Err("LOCAL_LINK_UNSUPPORTED");
        }
    }
    if command.as_deref().and_then(|a| a.to_str()) == Some("link-check") {
        let binary = args
            .next()
            .ok_or("USAGE: nbctl link-check <binary> <nb.app>")?;
        let app = args
            .next()
            .and_then(|a| a.into_string().ok())
            .filter(|a| matches!(a.as_str(), "nb.sound" | "nb.books" | "nb.selfcare"))
            .ok_or("USAGE: nbctl link-check <binary> <nb.sound|nb.books|nb.selfcare>")?;
        if args.next().is_some() {
            return Err("USAGE: nbctl link-check <binary> <nb.app>");
        }
        #[cfg(any(unix, windows))]
        {
            return sound_check::run_app(std::path::Path::new(&binary), false, &app).await;
        }
        #[cfg(not(any(unix, windows)))]
        {
            return Err("LOCAL_LINK_UNSUPPORTED");
        }
    }
    let operation = match command.as_deref().and_then(|a| a.to_str()) {
        Some("ping") => Operation::Ping,
        Some("capabilities") => Operation::ListCapabilities,
        _ => {
            return Err(
                "USAGE: nbctl <ping|capabilities|host-check|sound-check|link-check|packages|installations|catalogs|hub-release|mesh>",
            );
        }
    };
    if args.next().is_some() {
        return Err(
            "USAGE: nbctl <ping|capabilities|host-check|sound-check|link-check|packages|installations|catalogs|hub-release|mesh>",
        );
    }
    // Ruta vecina explícita: no se busca un ejecutable homónimo en PATH.
    let executable = std::env::current_exe().map_err(|_| "EXECUTABLE_PATH_ERROR")?;
    let service: PathBuf =
        executable.with_file_name(format!("nb-service{}", std::env::consts::EXE_SUFFIX));
    let mut command = Command::new(service);
    #[cfg(windows)]
    command.creation_flags(0x0800_0000);
    let mut child = command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit())
        .kill_on_drop(true)
        .spawn()
        .map_err(|_| "SERVICE_START_ERROR")?;
    let reader = child.stdout.take().ok_or("SERVICE_PIPE_ERROR")?;
    let writer = child.stdin.take().ok_or("SERVICE_PIPE_ERROR")?;
    let exchange = async {
        let mut client = Client::connect(reader, writer)
            .await
            .map_err(|_| "NEGOTIATION_ERROR")?;
        let result = client.call(operation).await.map_err(|_| "REQUEST_FAILED")?;
        if client
            .call(Operation::Shutdown)
            .await
            .map_err(|_| "SHUTDOWN_ERROR")?
            != ResultData::ShuttingDown
        {
            return Err("INVALID_SHUTDOWN_RESPONSE");
        }
        drop(client);
        if !child
            .wait()
            .await
            .map_err(|_| "SERVICE_WAIT_ERROR")?
            .success()
        {
            return Err("SERVICE_EXIT_ERROR");
        }
        serde_json::to_string(&result).map_err(|_| "SERIALIZATION_ERROR")
    };
    match timeout(Duration::from_secs(10), exchange).await {
        Ok(Ok(output)) => {
            println!("{output}");
            Ok(())
        }
        result => {
            // Recoger explícitamente el hijo también en fallo; kill_on_drop es la red final.
            let _ = child.kill().await;
            match result {
                Ok(Err(error)) => Err(error),
                _ => Err("REQUEST_TIMEOUT"),
            }
        }
    }
}
