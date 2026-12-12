//! Presencia del Hub para las apps de la suite.
//!
//! Como un lanzador de juegos, mientras haya una app de NB abierta el Hub debe
//! estar vivo en segundo plano. Cada app mira esta carpeta compartida:
//!
//! - `hub.lock`: el Hub lo mantiene bloqueado mientras vive; el sistema lo
//!   libera solo si el proceso muere, aunque sea a la fuerza.
//! - `hub-ruta`: el ejecutable con el que arrancar el Hub de nuevo.
//! - `salida-voluntaria`: quien cerró el Hub desde su menú lo quiere cerrado;
//!   las apps no lo reabren.
//! - `actualizando`: el Hub se está reemplazando; las apps esperan.
use std::{
    fs::{self, File, OpenOptions},
    path::PathBuf,
    sync::OnceLock,
};

/// Argumento con el que las apps arrancan el Hub sin ventana.
pub const SEGUNDO_PLANO: &str = "--segundo-plano";

static CERROJO: OnceLock<File> = OnceLock::new();

/// La carpeta compartida con las apps, igual en todas ellas.
pub fn carpeta() -> Option<PathBuf> {
    #[cfg(target_os = "windows")]
    let base = std::env::var_os("LOCALAPPDATA").map(PathBuf::from);
    #[cfg(target_os = "macos")]
    let base = std::env::var_os("HOME")
        .map(|h| PathBuf::from(h).join("Library").join("Application Support"));
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    let base = std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| {
            std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local").join("share"))
        });
    base.filter(|p| p.is_absolute())
        .map(|b| b.join("nb-digital").join("hub"))
}

/// Este arranque viene de una app y no debe abrir ventana.
pub fn en_segundo_plano() -> bool {
    std::env::args_os().any(|a| a == SEGUNDO_PLANO)
}

/// Anuncia que el Hub está vivo. Una copia de prueba aislada no se anuncia.
pub fn anunciar() {
    if std::env::var_os("NB_HUB_TEST_DIR").is_some() {
        return;
    }
    let Some(dir) = carpeta() else { return };
    if fs::create_dir_all(&dir).is_err() {
        return;
    }
    let _ = fs::remove_file(dir.join("salida-voluntaria"));
    let _ = fs::remove_file(dir.join("actualizando"));
    if let Ok(exe) = std::env::current_exe().and_then(|e| e.canonicalize()) {
        let temporal = dir.join("hub-ruta.tmp");
        if fs::write(&temporal, exe.as_os_str().as_encoded_bytes()).is_ok() {
            let _ = fs::rename(&temporal, dir.join("hub-ruta"));
        }
    }
    let Ok(archivo) = OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(dir.join("hub.lock"))
    else {
        return;
    };
    // Una app puede estar comprobándolo justo ahora: esperar a que lo suelte.
    let _ = std::thread::Builder::new()
        .name("presencia-hub".into())
        .spawn(move || {
            if archivo.lock().is_ok() {
                let _ = CERROJO.set(archivo);
            }
        });
}

fn marcar(nombre: &str) {
    if let Some(dir) = carpeta() {
        let _ = fs::create_dir_all(&dir);
        let _ = fs::write(dir.join(nombre), b"1\n");
    }
}

/// El usuario cerró el Hub desde su menú: las apps lo respetan.
pub fn salida_voluntaria() {
    if std::env::var_os("NB_HUB_TEST_DIR").is_none() {
        marcar("salida-voluntaria");
    }
}

/// El Hub va a reemplazarse y reiniciarse.
pub fn actualizando() {
    if std::env::var_os("NB_HUB_TEST_DIR").is_none() {
        marcar("actualizando");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn la_carpeta_es_absoluta_y_comun() {
        if let Some(dir) = carpeta() {
            assert!(dir.is_absolute());
            assert!(dir.ends_with(PathBuf::from("nb-digital").join("hub")));
        }
    }
}
