//! Solo ubicaciones públicas de instalación. Nunca comandos UninstallString ni ejecución de shell.
use super::{APPS, Candidate, Source, recognized_filename};
use std::path::{Path, PathBuf};
use winreg::{
    RegKey,
    enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_READ, KEY_WOW64_32KEY, KEY_WOW64_64KEY},
};
fn icon_path(value: &str) -> Option<PathBuf> {
    let text = value.trim();
    let text = if let Some(rest) = text.strip_prefix('"') {
        rest.split_once('"')?.0
    } else {
        text.rsplit_once(',').map_or(text, |(path, _)| path)
    };
    let path = PathBuf::from(text);
    path.is_absolute().then_some(path)
}
/// Consulta únicamente ubicaciones de registro admitidas para la aplicación conocida.
pub(super) fn candidates(limited: &mut bool) -> Vec<Candidate> {
    let mut result = Vec::new();
    for hive in [HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE] {
        for view in [KEY_WOW64_64KEY, KEY_WOW64_32KEY] {
            let hive = RegKey::predef(hive);
            for (id, _, binary) in APPS {
                if let Ok(key) = hive.open_subkey_with_flags(
                    format!(r"SOFTWARE\Microsoft\Windows\CurrentVersion\App Paths\{binary}.exe"),
                    KEY_READ | view,
                ) && let Ok(value) = key.get_value::<String, _>("")
                    && let Some(path) = icon_path(&value)
                    && path.file_name().is_some_and(|n| {
                        n.to_string_lossy()
                            .eq_ignore_ascii_case(&format!("{binary}.exe"))
                    })
                {
                    result.push(Candidate {
                        id,
                        path,
                        source: Source::Registry,
                    });
                }
            }
            if let Ok(root) = hive.open_subkey_with_flags(
                r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall",
                KEY_READ | view,
            ) {
                for (index, name) in root.enum_keys().enumerate().take(super::MAX_ENTRIES + 1) {
                    if index == super::MAX_ENTRIES {
                        *limited = true;
                        break;
                    }
                    let Ok(name) = name else {
                        continue;
                    };
                    let Ok(key) = root.open_subkey_with_flags(name, KEY_READ | view) else {
                        continue;
                    };
                    let Ok(name) = key.get_value::<String, _>("DisplayName") else {
                        continue;
                    };
                    let Some((id, _, binary)) = APPS
                        .iter()
                        .find(|(_, expected, _)| name.eq_ignore_ascii_case(expected))
                    else {
                        continue;
                    };
                    if let Ok(folder) = key.get_value::<String, _>("InstallLocation") {
                        let folder = Path::new(&folder);
                        if folder.is_absolute() {
                            result.push(Candidate {
                                id,
                                path: folder.join(format!("{binary}.exe")),
                                source: Source::Registry,
                            });
                            // NB Books también se publica optimizado para AVX2.
                            if binary.ends_with("nb-books") {
                                result.push(Candidate {
                                    id,
                                    path: folder.join(format!("{binary}-avx2.exe")),
                                    source: Source::Registry,
                                });
                            }
                        }
                    }
                    if let Ok(value) = key.get_value::<String, _>("DisplayIcon")
                        && let Some(path) = icon_path(&value)
                        && path.file_name().is_some_and(|n| {
                            recognized_filename(&n.to_string_lossy(), binary)
                                && n.to_string_lossy().to_ascii_lowercase().ends_with(".exe")
                        })
                    {
                        result.push(Candidate {
                            id,
                            path,
                            source: Source::Registry,
                        });
                    }
                }
            }
        }
    }
    result
}
