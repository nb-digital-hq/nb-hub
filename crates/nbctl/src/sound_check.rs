//! Recorrido de desarrollo con la aplicación real y datos temporales prescindibles.
use nb_capability::port::{Bootstrap, Client, Reply};
use nb_protocol::{
    capability::{ChangeResult, Epoch, Snapshot},
    frame::{read_frame, write_frame},
    host::Credential,
    local,
};
use serde_json::Value;
use std::{
    path::Path,
    process::Stdio,
    time::{Duration, Instant},
};
use tokio::{
    process::{Child, ChildStdin, Command},
    time::{sleep, timeout},
};

type Link = (
    Child,
    ChildStdin,
    Client,
    Snapshot<Value>,
    Epoch,
    Credential,
);

async fn launch(binary: &Path, directory: &Path, app: &str) -> Result<Link, &'static str> {
    let session = local::new_session().map_err(|_| "SOUND_ENTROPY_ERROR")?;
    let credential = local::new_credential().map_err(|_| "SOUND_ENTROPY_ERROR")?;
    let mut command = Command::new(binary);
    #[cfg(windows)]
    command.creation_flags(0x0800_0000);
    let mut child = command
        .arg("--nb-hub")
        // Perfil aislado para cualquiera de las tres apps hijas.
        .env("NB_SOUND_TEST_DIR", directory)
        .env("NB_BOOKS_TEST_DIR", directory.join("books"))
        .env("NB_SELFCARE_TEST_DIR", directory.join("selfcare"))
        .env("XDG_MUSIC_DIR", directory.join("empty-music"))
        .env("XDG_DATA_HOME", directory.join("xdg-data"))
        .env("XDG_CONFIG_HOME", directory.join("xdg-config"))
        .env("XDG_CACHE_HOME", directory.join("xdg-cache"))
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .kill_on_drop(true)
        .spawn()
        .map_err(|_| "SOUND_START_ERROR")?;
    let pid = child.id().ok_or("SOUND_PID_ERROR")?;
    let mut writer = child.stdin.take().ok_or("SOUND_PIPE_ERROR")?;
    write_frame(
        &mut writer,
        &Bootstrap {
            session: session.clone(),
            credential: credential.clone(),
        },
    )
    .await
    .map_err(|_| "SOUND_BOOTSTRAP_ERROR")?;
    let (client, snapshot) = timeout(Duration::from_secs(45), async {
        loop {
            if child.try_wait().map_err(|_| "SOUND_WAIT_ERROR")?.is_some() {
                return Err("SOUND_EXITED_BEFORE_LINK");
            }
            if let Ok(link) = Client::connect(&session, credential.clone(), pid).await {
                return Ok(link);
            }
            sleep(Duration::from_millis(50)).await;
        }
    })
    .await
    .map_err(|_| "SOUND_LINK_TIMEOUT")??;
    if String::from(snapshot.key.app_id.clone()) != app
        || String::from(snapshot.key.capability_id.clone()) != "backup.frequency"
    {
        return Err("SOUND_IDENTITY_MISMATCH");
    }
    Ok((child, writer, client, snapshot, session, credential))
}

fn snapshot(reply: Reply) -> Result<Snapshot<Value>, &'static str> {
    match reply {
        Reply::Snapshot(s) => Ok(s),
        _ => Err("SOUND_SNAPSHOT_EXPECTED"),
    }
}
async fn set(
    client: &mut Client,
    old: &Snapshot<Value>,
    days: u32,
) -> Result<Snapshot<Value>, &'static str> {
    match client
        .change(old.revision.clone(), days.into())
        .await
        .map_err(|_| "SOUND_CHANGE_ERROR")?
    {
        Reply::Change(ChangeResult::Applied(s) | ChangeResult::Unchanged(s)) if s.value == days => {
            Ok(s)
        }
        _ => Err("SOUND_COMMIT_EXPECTED"),
    }
}

async fn lose_response(
    client: &mut Client,
    session: &Epoch,
    credential: Credential,
    pid: u32,
    previous: &Snapshot<Value>,
) -> Result<Snapshot<Value>, &'static str> {
    // El arnés usa el contrato wire y cierra sin consumir la respuesta del cambio.
    let mut stream = local::connect_endpoint(
        &local::path_for(session).map_err(|_| "SOUND_PATH_ERROR")?,
        pid,
    )
    .await
    .map_err(|_| "SOUND_LOST_RESPONSE_CONNECT_ERROR")?;
    write_frame(&mut stream, &serde_json::json!({"id":1,"method":"hello","params":{"version":1,"credential":credential}})).await.map_err(|_| "SOUND_LOST_RESPONSE_SEND_ERROR")?;
    let hello: Value = timeout(Duration::from_secs(5), read_frame(&mut stream))
        .await
        .map_err(|_| "SOUND_LOST_RESPONSE_HELLO_TIMEOUT")?
        .map_err(|_| "SOUND_LOST_RESPONSE_HELLO_ERROR")?
        .ok_or("SOUND_LOST_RESPONSE_HELLO_ERROR")?;
    if hello["id"] != 1 || hello["status"] != "snapshot" {
        return Err("SOUND_LOST_RESPONSE_HELLO_ERROR");
    }
    write_frame(&mut stream, &serde_json::json!({"id":2,"method":"change","params":{"expected":previous.revision,"command":1}})).await.map_err(|_| "SOUND_LOST_RESPONSE_SEND_ERROR")?;
    drop(stream);
    let recovered = timeout(Duration::from_secs(5), async {
        loop {
            let current = snapshot(client.read().await.map_err(|_| "SOUND_RECONCILE_ERROR")?)?;
            if current.value == 1
                && current.revision.sequence.get() == previous.revision.sequence.get() + 1
            {
                return Ok::<_, &'static str>(current);
            }
            sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .map_err(|_| "SOUND_LOST_RESPONSE_NOT_COMMITTED")??;
    if !matches!(client.change(previous.revision.clone(), 30.into()).await.map_err(|_| "SOUND_RECONCILE_ERROR")?, Reply::Change(ChangeResult::Conflict(ref s)) if *s == recovered)
    {
        return Err("SOUND_LOST_RESPONSE_STALE_WRITE_ACCEPTED");
    }
    Ok(recovered)
}

async fn check_ui(binary: &Path, phase: &str) -> Result<(), &'static str> {
    // El binario de desarrollo está en <Sound>/src-tauri/target/debug/nb-sound.
    let root = binary.ancestors().nth(4).ok_or("SOUND_UI_ROOT_ERROR")?;
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../scripts/sound-ui-check.mjs");
    let result = timeout(
        Duration::from_secs(60),
        Command::new("node")
            .arg(script)
            .arg(root)
            .arg(phase)
            .kill_on_drop(true)
            .status(),
    )
    .await
    .map_err(|_| "SOUND_UI_TIMEOUT")?
    .map_err(|_| "SOUND_UI_START_ERROR")?;
    if result.success() {
        Ok(())
    } else {
        Err("SOUND_UI_FAILED")
    }
}

/// Ensaya el puerto real del propietario sin registrar fixtures como aplicaciones.
///
/// # Errors
///
/// Devuelve códigos estables ante argumentos inválidos, transporte cerrado o rechazo del dominio solicitado.
pub async fn run(binary: &Path, ui: bool) -> Result<(), &'static str> {
    run_app(binary, ui, "nb.sound").await
}

/// El mismo recorrido de enlace con cualquier app hija (`nb.sound`, `nb.books`, `nb.selfcare`).
///
/// # Errors
///
/// Devuelve códigos estables ante transporte cerrado, identidad distinta o rechazo del dominio.
pub async fn run_app(binary: &Path, ui: bool, app: &str) -> Result<(), &'static str> {
    let binary = binary
        .canonicalize()
        .map_err(|_| "SOUND_BINARY_NOT_FOUND")?;
    let directory = tempfile::tempdir().map_err(|_| "SOUND_TEST_DIRECTORY_ERROR")?;
    std::fs::create_dir(directory.path().join("empty-music"))
        .map_err(|_| "SOUND_TEST_DIRECTORY_ERROR")?;
    let (mut child, writer, mut client, initial, session, credential) =
        launch(&binary, directory.path(), app).await?;
    let daily = set(&mut client, &initial, 1).await?;
    if ui {
        check_ui(&binary, "prepare").await?;
    }
    let start = Instant::now();
    let weekly = set(&mut client, &daily, 7).await?;
    println!(
        "{app}: cambio semanal confirmado en {} ms (ida y vuelta local).",
        start.elapsed().as_millis()
    );

    if !matches!(client.change(daily.revision.clone(), 30.into()).await.map_err(|_| "SOUND_CONFLICT_ERROR")?, Reply::Change(ChangeResult::Conflict(s)) if s == weekly)
    {
        return Err("SOUND_STALE_WRITE_ACCEPTED");
    }
    if !matches!(
        client
            .change(weekly.revision.clone(), 3.into())
            .await
            .map_err(|_| "SOUND_INVALID_INPUT_ERROR")?,
        Reply::Error(nb_protocol::capability::ResourceError::InvalidInput)
    ) {
        return Err("SOUND_INVALID_VALUE_ACCEPTED");
    }
    if Client::connect(
        &session,
        Credential::from_secret("0".repeat(64)).ok_or("SOUND_CREDENTIAL_ERROR")?,
        child.id().ok_or("SOUND_PID_ERROR")?,
    )
    .await
    .is_ok()
    {
        return Err("SOUND_UNAUTHORIZED_ACCESS");
    }
    if ui {
        let watch = async {
            loop {
                match client
                    .observe(weekly.revision.clone(), 5000)
                    .await
                    .map_err(|_| "SOUND_OBSERVE_ERROR")?
                {
                    Reply::Snapshot(s) if s.value == 30 => return Ok(()),
                    Reply::NoChange => {}
                    _ => return Err("SOUND_NATIVE_EVENT_MISMATCH"),
                }
            }
        };
        let (window, event) = tokio::join!(
            check_ui(&binary, "finish"),
            timeout(Duration::from_secs(55), watch)
        );
        window?;
        event.map_err(|_| "SOUND_NATIVE_EVENT_TIMEOUT")??;
    }
    let confirmed = snapshot(client.read().await.map_err(|_| "SOUND_READ_ERROR")?)?;
    if confirmed.value != if ui { 30 } else { 7 } {
        return Err("SOUND_CONFIRMED_VALUE_MISMATCH");
    }
    let recovered = lose_response(
        &mut client,
        &session,
        credential,
        child.id().ok_or("SOUND_PID_ERROR")?,
        &confirmed,
    )
    .await?;
    let confirmed = set(&mut client, &recovered, if ui { 30 } else { 7 }).await?;
    drop(writer);
    timeout(Duration::from_secs(5), async {
        loop {
            if local::endpoint_is_closed(
                &local::path_for(&session).map_err(|_| "SOUND_PATH_ERROR")?,
            )
            .map_err(|_| "SOUND_ENDPOINT_ERROR")?
            {
                return Ok::<_, &'static str>(());
            }
            sleep(Duration::from_millis(20)).await;
        }
    })
    .await
    .map_err(|_| "SOUND_LINK_NOT_CLOSED")??;
    if child.try_wait().map_err(|_| "SOUND_WAIT_ERROR")?.is_some() {
        return Err("SOUND_EXITED_WITH_LINK");
    }
    if ui {
        check_ui(&binary, "disconnected").await?;
    }
    #[cfg(target_os = "linux")]
    if let Ok(status) = std::fs::read_to_string(format!(
        "/proc/{}/status",
        child.id().ok_or("SOUND_PID_ERROR")?
    )) {
        for line in status
            .lines()
            .filter(|line| line.starts_with("VmRSS:") || line.starts_with("Threads:"))
        {
            println!("{app} con ventana: {line}");
        }
    }
    child.kill().await.map_err(|_| "SOUND_STOP_ERROR")?;
    let (mut reopened, writer, mut client, restored, _, _) =
        launch(&binary, directory.path(), app).await?;
    if restored.value != confirmed.value
        || restored.revision.epoch == confirmed.revision.epoch
        || restored.revision.sequence != confirmed.revision.sequence
        || restored.key != confirmed.key
    {
        return Err("SOUND_PERSISTENCE_ERROR");
    }
    if !matches!(
        client
            .change(confirmed.revision, 1.into())
            .await
            .map_err(|_| "SOUND_OLD_EPOCH_ERROR")?,
        Reply::Change(ChangeResult::Conflict(_))
    ) {
        return Err("SOUND_OLD_EPOCH_ACCEPTED");
    }
    drop(writer);
    reopened.kill().await.map_err(|_| "SOUND_STOP_ERROR")?;
    println!(
        "{app}: commit real, validación, conflicto, autorización, respuesta perdida reconciliada, cierre del enlace y reapertura comprobados con datos temporales."
    );
    Ok(())
}
