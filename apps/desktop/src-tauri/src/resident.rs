//! Supervisor nativo: la ventana es prescindible; la autoridad del host no lo es.
use crate::{distribution::Distribution, runtime::Runtime};
use serde::Serialize;
use std::{
    sync::{
        Mutex,
        atomic::{AtomicBool, Ordering},
    },
    time::Duration,
};
use tauri::{
    Emitter, Manager,
    menu::{Menu, MenuItem},
    tray::TrayIconBuilder,
};

/// Ciclo de vida de ventana, bandeja y salida; el webview no es dueño del servicio.
pub struct Resident {
    window_gate: tokio::sync::Mutex<()>,
    exiting: AtomicBool,
    exit_guard: Mutex<Option<crate::distribution::JobGuard>>,
    tray_created: AtomicBool,
    tray_available: AtomicBool,
    healthy: AtomicBool,
    locale: Mutex<String>,
    menu: Mutex<Option<Menu<tauri::Wry>>>,
    notice: Mutex<Option<&'static str>>,
    /// Cerrar la ventana la deja en la bandeja (`true`) o sale de NB Hub (`false`).
    keep_in_tray: AtomicBool,
}

impl Default for Resident {
    fn default() -> Self {
        Self {
            window_gate: tokio::sync::Mutex::default(),
            exiting: AtomicBool::default(),
            exit_guard: Mutex::default(),
            tray_created: AtomicBool::default(),
            tray_available: AtomicBool::default(),
            healthy: AtomicBool::default(),
            locale: Mutex::new("es".to_owned()),
            menu: Mutex::default(),
            notice: Mutex::default(),
            keep_in_tray: AtomicBool::new(true),
        }
    }
}

const PREFERENCES: &str = "resident.json";

/// Idioma de la interfaz para los textos nativos (diálogos, nombres por defecto)
/// que se crean fuera del WebView.
static IDIOMA: Mutex<String> = Mutex::new(String::new());

/// Elige el texto nativo en el idioma activo de NB Hub.
pub fn texto(es: &'static str, en: &'static str, pt: &'static str) -> &'static str {
    let idioma = IDIOMA.lock().unwrap_or_else(|e| e.into_inner());
    text(&idioma, es, en, pt)
}

fn fijar_idioma(locale: &str) {
    locale.clone_into(&mut IDIOMA.lock().unwrap_or_else(|e| e.into_inner()));
}

#[derive(Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
/// Lo que el supervisor necesita saber antes de que exista ninguna ventana.
struct Preferences {
    locale: String,
    keep_in_tray: bool,
}

fn preferences_path(app: &tauri::AppHandle) -> Option<std::path::PathBuf> {
    app.path()
        .app_config_dir()
        .ok()
        .map(|d| d.join(PREFERENCES))
}

fn load_preferences(app: &tauri::AppHandle) {
    let state = app.state::<Resident>();
    let read = preferences_path(app)
        .and_then(|p| std::fs::read(p).ok())
        .and_then(|b| serde_json::from_slice::<Preferences>(&b).ok());
    let (locale, keep) = read.map_or(("es".to_owned(), true), |p| (p.locale, p.keep_in_tray));
    if ["es", "en", "pt"].contains(&locale.as_str()) {
        fijar_idioma(&locale);
        *state.locale.lock().unwrap_or_else(|e| e.into_inner()) = locale;
    }
    state.keep_in_tray.store(keep, Ordering::Release);
}

fn save_preferences(app: &tauri::AppHandle) {
    let state = app.state::<Resident>();
    let preferences = Preferences {
        locale: state
            .locale
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clone(),
        keep_in_tray: state.keep_in_tray.load(Ordering::Acquire),
    };
    let (Some(path), Ok(json)) = (preferences_path(app), serde_json::to_vec(&preferences)) else {
        return;
    };
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let partial = path.with_extension(format!("{}.partial", std::process::id()));
    if std::fs::write(&partial, json).is_ok() && std::fs::rename(&partial, &path).is_err() {
        let _ = std::fs::remove_file(&partial);
    }
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
/// Estado efectivo del host y bandeja, sin confundir configuración con disponibilidad.
pub struct Status {
    tray_available: bool,
    host_ready: bool,
    window_open: bool,
    exiting: bool,
    notice: Option<&'static str>,
    keep_in_tray: bool,
}
fn text<'a>(locale: &str, es: &'a str, en: &'a str, pt: &'a str) -> &'a str {
    match locale {
        "en" => en,
        "pt" => pt,
        _ => es,
    }
}

/// Crea la bandeja y su observación de salud sin habilitar inicio automático del sistema.
pub fn setup(app: &tauri::AppHandle) {
    // El idioma y la bandeja se leen del disco: el menú nace ya traducido aunque
    // la ventana no se haya abierto todavía.
    load_preferences(app);
    let create = || -> tauri::Result<()> {
        let open = MenuItem::with_id(app, "resident.open", "Abrir NB Hub", true, None::<&str>)?;
        let health = MenuItem::with_id(
            app,
            "resident.health",
            "Comprobando servicio…",
            false,
            None::<&str>,
        )?;
        let status =
            MenuItem::with_id(app, "resident.status", "Ver conexiones", true, None::<&str>)?;
        let quit_item =
            MenuItem::with_id(app, "resident.quit", "Salir de NB Hub", true, None::<&str>)?;
        let menu = Menu::with_items(app, &[&open, &health, &status, &quit_item])?;
        let mut builder = TrayIconBuilder::with_id("resident")
            .menu(&menu)
            .tooltip("NB Hub");
        if let Some(icon) = app.default_window_icon() {
            builder = builder.icon(icon.clone());
        }
        builder
            .on_menu_event(|app, event| {
                let app = app.clone();
                match event.id.as_ref() {
                    "resident.open" => {
                        tauri::async_runtime::spawn(async move {
                            let _ = open_main(&app, false).await;
                        });
                    }
                    "resident.status" => {
                        tauri::async_runtime::spawn(async move {
                            let _ = open_main(&app, true).await;
                        });
                    }
                    "resident.quit" => {
                        tauri::async_runtime::spawn(async move {
                            let _ = quit(&app).await;
                        });
                    }
                    _ => {}
                }
            })
            .build(app)?;
        *app.state::<Resident>()
            .menu
            .lock()
            .unwrap_or_else(|e| e.into_inner()) = Some(menu);
        update_menu(app);
        Ok(())
    };
    app.state::<Resident>()
        .tray_created
        .store(create().is_ok(), Ordering::Release);
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        loop {
            refresh(&app).await;
            tokio::time::sleep(Duration::from_secs(60)).await;
        }
    });
}

#[cfg(target_os = "linux")]
fn platform_tray_available() -> bool {
    let Ok(connection) = dbus::blocking::Connection::new_session() else {
        return false;
    };
    let proxy = connection.with_proxy(
        "org.freedesktop.DBus",
        "/org/freedesktop/DBus",
        Duration::from_millis(500),
    );
    let owner: Result<(bool,), _> = proxy.method_call(
        "org.freedesktop.DBus",
        "NameHasOwner",
        ("org.kde.StatusNotifierWatcher",),
    );
    if !owner.is_ok_and(|(exists,)| exists) {
        return false;
    }
    use dbus::blocking::stdintf::org_freedesktop_dbus::Properties;
    connection
        .with_proxy(
            "org.kde.StatusNotifierWatcher",
            "/StatusNotifierWatcher",
            Duration::from_millis(500),
        )
        .get::<bool>(
            "org.kde.StatusNotifierWatcher",
            "IsStatusNotifierHostRegistered",
        )
        .unwrap_or(false)
}
#[cfg(not(target_os = "linux"))]
fn platform_tray_available() -> bool {
    true
}

async fn check_tray(app: &tauri::AppHandle) -> bool {
    let available = app.state::<Resident>().tray_created.load(Ordering::Acquire)
        && tauri::async_runtime::spawn_blocking(platform_tray_available)
            .await
            .unwrap_or(false);
    app.state::<Resident>()
        .tray_available
        .store(available, Ordering::Release);
    available
}
async fn refresh(app: &tauri::AppHandle) {
    if app.state::<Resident>().exiting.load(Ordering::Acquire) {
        return;
    }
    check_tray(app).await;
    let state = app.state::<tokio::sync::Mutex<Runtime>>();
    let mut runtime = state.lock().await;
    if app.state::<Resident>().exiting.load(Ordering::Acquire) {
        return;
    }
    let healthy = runtime.service_health(app).await;
    app.state::<Resident>()
        .healthy
        .store(healthy, Ordering::Release);
    drop(runtime);
    update_menu(app);
    if !app
        .state::<Resident>()
        .tray_available
        .load(Ordering::Acquire)
        && app.get_webview_window("main").is_none()
    {
        let _ = open_main(app, false).await;
    }
}
fn update_menu(app: &tauri::AppHandle) {
    let state = app.state::<Resident>();
    let locale = state.locale.lock().unwrap_or_else(|e| e.into_inner());
    let menu = state.menu.lock().unwrap_or_else(|e| e.into_inner());
    let Some(menu) = menu.as_ref() else {
        return;
    };
    let busy = state
        .notice
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .is_some();
    for (id, label) in [
        (
            "resident.open",
            text(&locale, "Abrir NB Hub", "Open NB Hub", "Abrir NB Hub"),
        ),
        (
            "resident.health",
            if busy {
                text(
                    &locale,
                    "Hay una operación en curso",
                    "An operation is in progress",
                    "Há uma operação em andamento",
                )
            } else if state.healthy.load(Ordering::Acquire) {
                text(
                    &locale,
                    "Servicio activo",
                    "Service active",
                    "Serviço ativo",
                )
            } else {
                text(
                    &locale,
                    "Servicio no disponible",
                    "Service unavailable",
                    "Serviço indisponível",
                )
            },
        ),
        (
            "resident.status",
            text(
                &locale,
                "Ver conexiones",
                "View connections",
                "Ver conexões",
            ),
        ),
        (
            "resident.quit",
            text(&locale, "Salir de NB Hub", "Quit NB Hub", "Sair do NB Hub"),
        ),
    ] {
        if let Some(item) = menu.get(id).and_then(|item| item.as_menuitem().cloned()) {
            let _ = item.set_text(label);
        }
    }
}

/// Reabre o enfoca la única ventana sobre el supervisor residente existente.
///
/// # Errors
///
/// Devuelve un código estable ante selección inválida, servicio no disponible o rechazo de la operación, sin datos privados.
pub async fn open_main(app: &tauri::AppHandle, connections: bool) -> Result<(), &'static str> {
    let state = app.state::<Resident>();
    let _gate = state.window_gate.lock().await;
    if state.exiting.load(Ordering::Acquire) {
        return Err("RESIDENT_EXITING");
    }
    let existing = app.get_webview_window("main");
    let was_open = existing.is_some();
    let window = if let Some(window) = existing {
        window
    } else {
        let mut config = app
            .config()
            .app
            .windows
            .first()
            .ok_or("WINDOW_CONFIG_MISSING")?
            .clone();
        if connections {
            config.url = tauri::WebviewUrl::App("index.html#connections".into());
        }
        config.visible = false;
        let window = tauri::WebviewWindowBuilder::from_config(app, &config)
            .map_err(|_| "WINDOW_OPEN_FAILED")?
            .build()
            .map_err(|_| "WINDOW_OPEN_FAILED")?;
        if let Ok(dir) = app.path().app_config_dir() {
            crate::geometria::restaurar(&window, &dir);
        }
        window
    };
    if connections && was_open {
        // El fragmento conserva la intención aun si el frontend todavía no está montado.
        let _ = window.eval("location.hash = 'connections'");
    }
    let _ = window.unminimize();
    window
        .show()
        .and_then(|_| window.set_focus())
        .map_err(|_| "WINDOW_OPEN_FAILED")
}

/// Destruye el webview si la persona quiere seguir en la bandeja y hay bandeja
/// operativa; en otro caso termina ordenadamente.
pub async fn close_main(app: &tauri::AppHandle) {
    let keep = app.state::<Resident>().keep_in_tray.load(Ordering::Acquire);
    if !keep || !check_tray(app).await {
        let _ = quit(app).await;
        return;
    }
    let state = app.state::<Resident>();
    let _gate = state.window_gate.lock().await;
    if !state.exiting.load(Ordering::Acquire)
        && let Some(window) = app.get_webview_window("main")
    {
        // WebKitGTK conserva procesos en su caché incluso sin WebViews. Liberar
        // explícitamente el proceso de este único webview antes de destruirlo.
        #[cfg(target_os = "linux")]
        {
            let (sent, received) = tokio::sync::oneshot::channel();
            if window
                .with_webview(move |view| {
                    use webkit2gtk::WebViewExt;
                    view.inner().terminate_web_process();
                    let _ = sent.send(());
                })
                .is_ok()
            {
                let _ = received.await;
            }
        }
        let _ = window.destroy();
    }
}

async fn quit(app: &tauri::AppHandle) -> Result<(), &'static str> {
    let state = app.state::<Resident>();
    if state.exiting.swap(true, Ordering::AcqRel) {
        return Ok(());
    }
    let distribution = app.state::<Distribution>();
    let result = async {
        // Reutiliza la exclusión del gestor; no interrumpir instalación o reemplazo.
        let guard = distribution.claim_shutdown().map_err(|_| "RESIDENT_BUSY")?;
        let runtime = app.state::<tokio::sync::Mutex<Runtime>>();
        runtime
            .lock()
            .await
            .shutdown()
            .await
            .map_err(|_| "RESIDENT_BUSY")?;
        *state.exit_guard.lock().unwrap_or_else(|e| e.into_inner()) = Some(guard);
        crate::presencia::salida_voluntaria();
        app.exit(0);
        Ok(())
    }
    .await;
    if result.is_err() {
        state.exiting.store(false, Ordering::Release);
        *state.notice.lock().unwrap_or_else(|e| e.into_inner()) = Some("RESIDENT_BUSY");
        update_menu(app);
        let _ = app.emit("resident-notice", "RESIDENT_BUSY");
        let _ = open_main(app, false).await;
    }
    result
}

#[tauri::command]
/// Consulta disponibilidad real de bandeja, host y ventana.
pub async fn resident_status(
    app: tauri::AppHandle,
    locale: Option<String>,
    keep_in_tray: Option<bool>,
) -> Status {
    let state = app.state::<Resident>();
    let mut changed = false;
    if let Some(locale) = locale.filter(|s| ["es", "en", "pt"].contains(&s.as_str())) {
        let mut current = state.locale.lock().unwrap_or_else(|e| e.into_inner());
        if *current != locale {
            fijar_idioma(&locale);
            *current = locale;
            changed = true;
        }
        drop(current);
        update_menu(&app);
    }
    if let Some(keep) = keep_in_tray
        && state.keep_in_tray.swap(keep, Ordering::AcqRel) != keep
    {
        changed = true;
    }
    if changed {
        save_preferences(&app);
    }
    Status {
        tray_available: state.tray_available.load(Ordering::Acquire),
        host_ready: state.healthy.load(Ordering::Acquire),
        window_open: app.get_webview_window("main").is_some(),
        exiting: state.exiting.load(Ordering::Acquire),
        keep_in_tray: state.keep_in_tray.load(Ordering::Acquire),
        notice: state
            .notice
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .take(),
    }
}
#[tauri::command]
/// Solicita exclusión y salida ordenada de trabajos, host y aplicación.
///
/// # Errors
///
/// Devuelve un código estable ante selección inválida, servicio no disponible o rechazo de la operación, sin datos privados.
pub async fn quit_hub(app: tauri::AppHandle) -> Result<(), &'static str> {
    quit(&app).await
}
