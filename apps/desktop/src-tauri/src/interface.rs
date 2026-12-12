//! Puente del escritorio Tauri sobre el supervisor residente; la UI no es dueña de los datos propietarios.

#[tauri::command]
/// Aplica la escala nativa validada, evitando un zoom CSS divergente del viewport.
///
/// # Errors
///
/// Devuelve un código estable ante selección inválida, servicio no disponible o rechazo de la operación, sin datos privados.
pub fn set_interface_scale(window: tauri::WebviewWindow, percent: u16) -> Result<(), &'static str> {
    if ![75, 90, 100, 110, 125, 150].contains(&percent) {
        return Err("INTERFACE_SCALE_INVALID");
    }
    window
        .set_zoom(f64::from(percent) / 100.0)
        .map_err(|_| "INTERFACE_SCALE_FAILED")
}

/// El estado confirmado procede de la ventana nativa, nunca de una bandera del frontend.
#[tauri::command]
///
/// # Errors
///
/// Devuelve un código estable ante selección inválida, servicio no disponible o rechazo de la operación, sin datos privados.
pub fn set_fullscreen(window: tauri::WebviewWindow, enabled: bool) -> Result<bool, &'static str> {
    window
        .set_fullscreen(enabled)
        .map_err(|_| "FULLSCREEN_FAILED")?;
    window.is_fullscreen().map_err(|_| "FULLSCREEN_FAILED")
}

#[tauri::command]
///
/// # Errors
///
/// Devuelve un código estable ante selección inválida, servicio no disponible o rechazo de la operación, sin datos privados.
pub fn fullscreen_state(window: tauri::WebviewWindow) -> Result<bool, &'static str> {
    window.is_fullscreen().map_err(|_| "FULLSCREEN_FAILED")
}
