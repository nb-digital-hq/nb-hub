//! Coordinación del host residente y sus permisos; la autoridad de dominio sigue en cada app.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let host_mode = args.len() == 1 && args[0] == "--host";
    if !args.is_empty() && !host_mode {
        eprintln!("INVALID_ARGUMENTS");
        return ExitCode::from(2);
    }
    let runtime = match tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
    {
        Ok(runtime) => runtime,
        Err(_) => {
            eprintln!("RUNTIME_START_ERROR");
            return ExitCode::FAILURE;
        }
    };
    let result = if host_mode {
        #[cfg(any(unix, windows))]
        {
            runtime.block_on(nb_service::host::run(
                tokio::io::stdin(),
                tokio::io::stdout(),
            ))
        }
        #[cfg(not(any(unix, windows)))]
        {
            eprintln!("PERSISTENT_HOST_UNSUPPORTED");
            return ExitCode::from(2);
        }
    } else {
        runtime.block_on(nb_service::serve(tokio::io::stdin(), tokio::io::stdout()))
    };
    // Tokio usa lecturas bloqueantes para stdin: al vencer el plazo no esperamos
    // indefinidamente a ese hilo. El proceso termina y el SO cierra sus descriptores.
    runtime.shutdown_background();
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}
