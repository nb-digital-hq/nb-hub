//! Puente del escritorio Tauri sobre el supervisor residente; la UI no es dueña de los datos propietarios.

#![forbid(unsafe_code)]
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod cortafuegos;
mod discovery;
mod distribution;
mod geometria;
mod interface;
mod presencia;
mod profile;
mod resident;
mod runtime;
mod self_update;
use tauri::Manager;
fn main() {
    let constructor = tauri::Builder::default();
    // Con un perfil de prueba aislado (`NB_HUB_TEST_DIR`, junto con `XDG_*` temporales)
    // la copia de prueba no participa en la instancia única: no cede el control a la
    // sesión real del usuario.
    let constructor = if std::env::var_os("NB_HUB_TEST_DIR").is_some() {
        constructor
    } else {
        constructor.plugin(tauri_plugin_single_instance::init(|app, args, _cwd| {
            // Una app que pide el Hub en segundo plano no abre su ventana.
            if args.iter().any(|a| a == presencia::SEGUNDO_PLANO) {
                return;
            }
            let app = app.clone();
            tauri::async_runtime::spawn(async move {
                let _ = resident::open_main(&app, false).await;
            });
        }))
    };
    constructor
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .manage(resident::Resident::default())
        .manage(self_update::SelfUpdate::default())
        .manage(tokio::sync::Mutex::new(runtime::Runtime::default()))
        .manage(distribution::Distribution::default())
        .manage(discovery::Discovery::default())
        .manage(geometria::Ultima::default())
        .setup(|app| {
            // La primera ventana nace oculta para colocarla antes de mostrarla.
            // Arrancado por una app: queda solo como servicio, sin vista web.
            if let Some(window) = app.get_webview_window("main") {
                if presencia::en_segundo_plano() {
                    let _ = window.destroy();
                } else {
                    if let Ok(dir) = app.path().app_config_dir() {
                        geometria::restaurar(&window, &dir);
                    }
                    let _ = window.show();
                }
            }
            presencia::anunciar();
            resident::setup(app.handle());
            discovery::start(app.handle().clone());
            tauri::async_runtime::spawn(runtime::reanudar_mesh(app.handle().clone()));
            Ok(())
        })
        .on_window_event(|window, event| {
            if window.label() != "main" {
                return;
            }
            if matches!(
                event,
                tauri::WindowEvent::Resized(_) | tauri::WindowEvent::Moved(_)
            ) && let Some(principal) = window.app_handle().get_webview_window("main")
                && let Some(ahora) = geometria::observar(&principal)
            {
                let ultima = window.app_handle().state::<geometria::Ultima>();
                let mut guardada = ultima.0.lock().unwrap_or_else(|e| e.into_inner());
                *guardada = Some(geometria::combinar(*guardada, ahora));
            }
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                let guardada = *window
                    .app_handle()
                    .state::<geometria::Ultima>()
                    .0
                    .lock()
                    .unwrap_or_else(|e| e.into_inner());
                if let (Some(g), Ok(dir)) = (guardada, window.app_handle().path().app_config_dir())
                {
                    let _ = std::fs::create_dir_all(&dir);
                    geometria::guardar(&dir, &g);
                }
                api.prevent_close();
                let app = window.app_handle().clone();
                tauri::async_runtime::spawn(async move {
                    resident::close_main(&app).await;
                });
            }
        })
        .invoke_handler(tauri::generate_handler![
            resident::resident_status,
            resident::quit_hub,
            interface::set_interface_scale,
            interface::set_fullscreen,
            interface::fullscreen_state,
            self_update::hub_update_status,
            self_update::check_hub_update,
            self_update::prepare_hub_update,
            self_update::choose_hub_update,
            self_update::install_hub_update,
            runtime::mesh_command,
            cortafuegos::red_permisos,
            cortafuegos::red_permitir,
            runtime::infrastructure_command,
            runtime::infrastructure_pick,
            runtime::infrastructure_development,
            runtime::infrastructure_catalog,
            runtime::overview,
            profile::user_profile,
            profile::set_user_name,
            profile::restore_user_name,
            profile::choose_user_photo,
            profile::restore_user_photo,
            profile::set_device_name,
            profile::restore_device_name,
            runtime::use_detected_app,
            runtime::rescan_applications,
            runtime::choose_app,
            runtime::open_app,
            runtime::connect_sound,
            runtime::disconnect_sound,
            runtime::connect_books,
            runtime::disconnect_books,
            runtime::connect_selfcare,
            runtime::disconnect_selfcare,
            runtime::read_frequency,
            runtime::change_frequency,
            runtime::observe_frequency,
            distribution::distribution_status,
            distribution::check_sound_updates,
            distribution::reset_sound_preparation,
            distribution::prepare_sound,
            distribution::pause_sound,
            distribution::discard_sound_package,
            distribution::install_sound,
            distribution::uninstall_sound
        ])
        .build(tauri::generate_context!())
        .expect("HUB_START_FAILED")
        .run(|_, event| {
            // Conservar el supervisor aun sin ventanas. exit/restart explícitos sí terminan.
            if let tauri::RunEvent::ExitRequested {
                code: None, api, ..
            } = event
            {
                api.prevent_exit();
            }
        });
}
