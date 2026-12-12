//! Perfil local del usuario y nombre del equipo detectados desde el sistema operativo.
//! Admite personalización persistente y restauración explícita sin salir del equipo ni telemetría.

use serde::{Deserialize, Serialize};
use std::{
    fs::OpenOptions,
    io::Read,
    path::{Path, PathBuf},
};
use tauri::Manager;
use tauri_plugin_dialog::DialogExt;

const MAX_AVATAR_BYTES: u64 = 8 * 1024 * 1024;
const MAX_USER_NAME_CHARS: usize = 60;
const MAX_DEVICE_NAME_CHARS: usize = 80;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct StoredProfile {
    custom_name: Option<String>,
    has_custom_photo: bool,
    custom_device_name: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
/// Estado efectivo del perfil y del nombre del equipo para la interfaz principal.
pub struct UserProfile {
    pub name: String,
    pub os_name: String,
    pub is_custom_name: bool,
    pub photo_data_url: Option<String>,
    pub has_os_photo: bool,
    pub is_custom_photo: bool,
    pub device_name: String,
    pub os_device_name: String,
    pub is_custom_device_name: bool,
}

fn config_path(app: &tauri::AppHandle) -> Result<PathBuf, &'static str> {
    Ok(app
        .path()
        .app_config_dir()
        .map_err(|_| "PROFILE_STORAGE_FAILED")?
        .join("profile.json"))
}

fn custom_avatar_path(app: &tauri::AppHandle) -> Result<PathBuf, &'static str> {
    Ok(app
        .path()
        .app_data_dir()
        .map_err(|_| "PROFILE_STORAGE_FAILED")?
        .join("profile")
        .join("avatar"))
}

fn read_stored(path: &Path) -> StoredProfile {
    std::fs::read(path)
        .ok()
        .and_then(|bytes| serde_json::from_slice::<StoredProfile>(&bytes).ok())
        .unwrap_or_default()
}

fn write_stored(path: &Path, stored: &StoredProfile) -> Result<(), &'static str> {
    let parent = path.parent().ok_or("PROFILE_STORAGE_FAILED")?;
    std::fs::create_dir_all(parent).map_err(|_| "PROFILE_STORAGE_FAILED")?;
    let tmp = path.with_extension("json.tmp");
    let data = serde_json::to_vec(stored).map_err(|_| "PROFILE_STORAGE_FAILED")?;
    let mut opts = OpenOptions::new();
    opts.write(true).create(true).truncate(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.mode(0o600);
    }
    let mut file = opts.open(&tmp).map_err(|_| "PROFILE_STORAGE_FAILED")?;
    use std::io::Write;
    file.write_all(&data)
        .map_err(|_| "PROFILE_STORAGE_FAILED")?;
    file.sync_all().map_err(|_| "PROFILE_STORAGE_FAILED")?;
    std::fs::rename(&tmp, path).map_err(|_| "PROFILE_STORAGE_FAILED")?;
    Ok(())
}

fn sanitize_line(raw: &str, max_chars: usize) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.chars().any(char::is_control) {
        return None;
    }
    Some(trimmed.chars().take(max_chars).collect())
}

fn capitalize_login(login: &str) -> String {
    let clean = login.trim();
    let mut chars = clean.chars();
    let Some(first) = chars.next() else {
        return crate::resident::texto("Usuario", "User", "Usuário").to_owned();
    };
    first.to_uppercase().collect::<String>() + chars.as_str()
}

#[cfg(any(target_os = "linux", test))]
fn parse_passwd_gecos(passwd_content: &str, username: &str) -> Option<String> {
    for line in passwd_content.lines() {
        let mut fields = line.split(':');
        let Some(user) = fields.next() else {
            continue;
        };
        if user != username {
            continue;
        }
        let gecos = fields.nth(3).unwrap_or("");
        let full = gecos.split(',').next().unwrap_or("").trim();
        return sanitize_line(full, MAX_USER_NAME_CHARS);
    }
    None
}

fn os_username() -> Option<String> {
    std::env::var("USER")
        .or_else(|_| std::env::var("LOGNAME"))
        .or_else(|_| std::env::var("USERNAME"))
        .ok()
        .and_then(|s| sanitize_line(&s, MAX_USER_NAME_CHARS))
}

/// Detecta el nombre visible del usuario según las convenciones del sistema operativo actual.
pub fn os_user_name() -> String {
    #[cfg(target_os = "macos")]
    if let Ok(output) = std::process::Command::new("id").arg("-F").output()
        && output.status.success()
        && let Some(full) = sanitize_line(
            &String::from_utf8_lossy(&output.stdout),
            MAX_USER_NAME_CHARS,
        )
    {
        return full;
    }
    let login = os_username();
    #[cfg(target_os = "linux")]
    if let Some(ref user) = login
        && let Ok(passwd) = std::fs::read_to_string("/etc/passwd")
        && let Some(full) = parse_passwd_gecos(&passwd, user)
    {
        return full;
    }
    login
        .as_deref()
        .map(capitalize_login)
        .unwrap_or_else(|| crate::resident::texto("Usuario", "User", "Usuário").to_owned())
}

/// Detecta el nombre real del equipo configurado en el sistema operativo.
pub fn os_device_name() -> String {
    #[cfg(target_os = "macos")]
    if let Ok(output) = std::process::Command::new("scutil")
        .args(["--get", "ComputerName"])
        .output()
        && output.status.success()
        && let Some(name) = sanitize_line(
            &String::from_utf8_lossy(&output.stdout),
            MAX_DEVICE_NAME_CHARS,
        )
    {
        return name;
    }
    #[cfg(target_os = "linux")]
    for path in ["/proc/sys/kernel/hostname", "/etc/hostname"] {
        if let Ok(content) = std::fs::read_to_string(path)
            && let Some(name) = sanitize_line(&content, MAX_DEVICE_NAME_CHARS)
        {
            return name;
        }
    }
    if let Ok(output) = std::process::Command::new("hostname").output()
        && output.status.success()
        && let Some(name) = sanitize_line(
            &String::from_utf8_lossy(&output.stdout),
            MAX_DEVICE_NAME_CHARS,
        )
    {
        return name;
    }
    std::env::var("HOSTNAME")
        .or_else(|_| std::env::var("COMPUTERNAME"))
        .ok()
        .and_then(|s| sanitize_line(&s, MAX_DEVICE_NAME_CHARS))
        .unwrap_or_else(|| {
            crate::resident::texto("Equipo NB", "NB computer", "Computador NB").to_owned()
        })
}

fn detect_image_mime(bytes: &[u8]) -> Option<&'static str> {
    if bytes.starts_with(&[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A]) {
        return Some("image/png");
    }
    if bytes.starts_with(&[0xFF, 0xD8, 0xFF]) {
        return Some("image/jpeg");
    }
    if bytes.len() >= 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        return Some("image/webp");
    }
    if bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a") {
        return Some("image/gif");
    }
    None
}

fn read_validated_image(path: &Path) -> Option<(Vec<u8>, &'static str)> {
    let meta = std::fs::metadata(path).ok()?;
    if !meta.is_file() || meta.len() == 0 || meta.len() > MAX_AVATAR_BYTES {
        return None;
    }
    let file = std::fs::File::open(path).ok()?;
    let mut bytes = Vec::with_capacity(meta.len() as usize);
    file.take(MAX_AVATAR_BYTES + 1)
        .read_to_end(&mut bytes)
        .ok()?;
    if bytes.len() as u64 > MAX_AVATAR_BYTES {
        return None;
    }
    let mime = detect_image_mime(&bytes)?;
    Some((bytes, mime))
}

fn encode_base64(bytes: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let b0 = u32::from(chunk[0]);
        let b1 = chunk.get(1).copied().map(u32::from).unwrap_or(0);
        let b2 = chunk.get(2).copied().map(u32::from).unwrap_or(0);
        let combined = (b0 << 16) | (b1 << 8) | b2;
        out.push(TABLE[((combined >> 18) & 0x3F) as usize] as char);
        out.push(TABLE[((combined >> 12) & 0x3F) as usize] as char);
        out.push(if chunk.len() > 1 {
            TABLE[((combined >> 6) & 0x3F) as usize] as char
        } else {
            '='
        });
        out.push(if chunk.len() > 2 {
            TABLE[(combined & 0x3F) as usize] as char
        } else {
            '='
        });
    }
    out
}

fn image_data_url(bytes: &[u8], mime: &str) -> String {
    format!("data:{mime};base64,{}", encode_base64(bytes))
}

fn os_user_photo() -> Option<(Vec<u8>, &'static str)> {
    #[cfg(target_os = "linux")]
    {
        let mut candidates = Vec::new();
        if let Some(home) = std::env::var_os("HOME").map(PathBuf::from) {
            candidates.push(home.join(".face"));
            candidates.push(home.join(".face.icon"));
        }
        if let Some(user) = os_username() {
            candidates.push(PathBuf::from("/var/lib/AccountsService/icons").join(user));
        }
        for path in candidates {
            if let Some(found) = read_validated_image(&path) {
                return Some(found);
            }
        }
    }
    None
}

fn build_profile(
    app: &tauri::AppHandle,
    stored: &StoredProfile,
) -> Result<UserProfile, &'static str> {
    let os_name = os_user_name();
    let custom_name = stored
        .custom_name
        .as_deref()
        .and_then(|s| sanitize_line(s, MAX_USER_NAME_CHARS))
        .filter(|s| s != &os_name);
    let is_custom_name = custom_name.is_some();
    let name = custom_name.unwrap_or_else(|| os_name.clone());

    let os_device_name = os_device_name();
    let custom_device_name = stored
        .custom_device_name
        .as_deref()
        .and_then(|s| sanitize_line(s, MAX_DEVICE_NAME_CHARS))
        .filter(|s| s != &os_device_name);
    let is_custom_device_name = custom_device_name.is_some();
    let device_name = custom_device_name.unwrap_or_else(|| os_device_name.clone());

    let os_photo = os_user_photo();
    let has_os_photo = os_photo.is_some();
    let avatar_path = custom_avatar_path(app)?;
    let custom_photo = if stored.has_custom_photo {
        read_validated_image(&avatar_path)
    } else {
        None
    };
    let is_custom_photo = custom_photo.is_some();
    let photo_data_url = custom_photo
        .or(os_photo)
        .map(|(bytes, mime)| image_data_url(&bytes, mime));

    Ok(UserProfile {
        name,
        os_name,
        is_custom_name,
        photo_data_url,
        has_os_photo,
        is_custom_photo,
        device_name,
        os_device_name,
        is_custom_device_name,
    })
}

/// Devuelve el perfil efectivo del usuario y la identidad del equipo actual.
///
/// # Errors
///
/// Devuelve error estable si no es posible acceder a las rutas locales de configuración.
#[tauri::command]
pub fn user_profile(app: tauri::AppHandle) -> Result<UserProfile, &'static str> {
    let cfg = config_path(&app)?;
    let stored = read_stored(&cfg);
    build_profile(&app, &stored)
}

/// Guarda un nombre de usuario personalizado o restaura el del sistema si queda vacío.
///
/// # Errors
///
/// Devuelve error estable si falla la escritura segura de configuración.
#[tauri::command]
pub fn set_user_name(app: tauri::AppHandle, name: String) -> Result<UserProfile, &'static str> {
    let cfg = config_path(&app)?;
    let mut stored = read_stored(&cfg);
    let os_name = os_user_name();
    stored.custom_name = sanitize_line(&name, MAX_USER_NAME_CHARS).filter(|n| n != &os_name);
    write_stored(&cfg, &stored)?;
    build_profile(&app, &stored)
}

/// Restaura el nombre de usuario detectado del sistema operativo.
///
/// # Errors
///
/// Devuelve error estable si falla la escritura segura de configuración.
#[tauri::command]
pub fn restore_user_name(app: tauri::AppHandle) -> Result<UserProfile, &'static str> {
    let cfg = config_path(&app)?;
    let mut stored = read_stored(&cfg);
    stored.custom_name = None;
    write_stored(&cfg, &stored)?;
    build_profile(&app, &stored)
}

/// Permite elegir una foto local validada y la conserva para el perfil del hub.
///
/// # Errors
///
/// Devuelve error estable si falla el diálogo, la validación de imagen o el guardado local.
#[tauri::command]
pub async fn choose_user_photo(app: tauri::AppHandle) -> Result<Option<UserProfile>, &'static str> {
    let (sender, receiver) = tokio::sync::oneshot::channel();
    app.dialog()
        .file()
        .add_filter(
            crate::resident::texto("Imágenes", "Images", "Imagens"),
            &["png", "jpg", "jpeg", "webp", "gif"],
        )
        .set_title(crate::resident::texto(
            "Elegir foto de perfil",
            "Choose profile photo",
            "Escolher foto de perfil",
        ))
        .pick_file(move |file| {
            let _ = sender.send(file);
        });
    let Some(file) = receiver.await.map_err(|_| "PROFILE_DIALOG_FAILED")? else {
        return Ok(None);
    };
    let source = file.into_path().map_err(|_| "PROFILE_IMAGE_INVALID")?;
    let (bytes, _) = read_validated_image(&source).ok_or("PROFILE_IMAGE_INVALID")?;
    let avatar = custom_avatar_path(&app)?;
    let parent = avatar.parent().ok_or("PROFILE_STORAGE_FAILED")?;
    std::fs::create_dir_all(parent).map_err(|_| "PROFILE_STORAGE_FAILED")?;
    let tmp = avatar.with_extension("tmp");
    let mut opts = OpenOptions::new();
    opts.write(true).create(true).truncate(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.mode(0o600);
    }
    let mut out = opts.open(&tmp).map_err(|_| "PROFILE_STORAGE_FAILED")?;
    use std::io::Write;
    out.write_all(&bytes)
        .map_err(|_| "PROFILE_STORAGE_FAILED")?;
    out.sync_all().map_err(|_| "PROFILE_STORAGE_FAILED")?;
    std::fs::rename(&tmp, &avatar).map_err(|_| "PROFILE_STORAGE_FAILED")?;

    let cfg = config_path(&app)?;
    let mut stored = read_stored(&cfg);
    stored.has_custom_photo = true;
    write_stored(&cfg, &stored)?;
    build_profile(&app, &stored).map(Some)
}

/// Restaura la foto de perfil del sistema operativo o elimina la personalizada.
///
/// # Errors
///
/// Devuelve error estable si falla la actualización de configuración local.
#[tauri::command]
pub fn restore_user_photo(app: tauri::AppHandle) -> Result<UserProfile, &'static str> {
    let avatar = custom_avatar_path(&app)?;
    if avatar.exists() {
        let _ = std::fs::remove_file(&avatar);
    }
    let cfg = config_path(&app)?;
    let mut stored = read_stored(&cfg);
    stored.has_custom_photo = false;
    write_stored(&cfg, &stored)?;
    build_profile(&app, &stored)
}

/// Guarda un nombre personalizado para este equipo cuando difiere del nombre del sistema.
///
/// # Errors
///
/// Devuelve error estable si el nombre no es válido o falla la persistencia.
#[tauri::command]
pub fn set_device_name(app: tauri::AppHandle, name: String) -> Result<UserProfile, &'static str> {
    let clean = sanitize_line(&name, MAX_DEVICE_NAME_CHARS).ok_or("PROFILE_INVALID_NAME")?;
    let os_name = os_device_name();
    let cfg = config_path(&app)?;
    let mut stored = read_stored(&cfg);
    stored.custom_device_name = if clean == os_name { None } else { Some(clean) };
    write_stored(&cfg, &stored)?;
    build_profile(&app, &stored)
}

/// Restaura el nombre original de este equipo obtenido del sistema operativo.
///
/// # Errors
///
/// Devuelve error estable si falla la escritura segura de configuración.
#[tauri::command]
pub fn restore_device_name(app: tauri::AppHandle) -> Result<UserProfile, &'static str> {
    let cfg = config_path(&app)?;
    let mut stored = read_stored(&cfg);
    stored.custom_device_name = None;
    write_stored(&cfg, &stored)?;
    build_profile(&app, &stored)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gecos_extrae_nombre_y_base64_y_mime_son_estrictos() {
        let passwd = "alice:x:1000:1000:Alice Example,,,:/home/alice:/bin/bash\n";
        assert_eq!(
            parse_passwd_gecos(passwd, "alice").as_deref(),
            Some("Alice Example")
        );
        assert_eq!(parse_passwd_gecos(passwd, "bob"), None);
        assert_eq!(encode_base64(b"nb"), "bmI=");
        assert_eq!(
            detect_image_mime(&[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A]),
            Some("image/png")
        );
        assert_eq!(detect_image_mime(b"not-an-image"), None);
    }

    #[test]
    fn dispositivo_y_usuario_no_devuelven_cadenas_vacias() {
        assert!(!os_device_name().is_empty());
        assert!(!os_user_name().is_empty());
    }
}
