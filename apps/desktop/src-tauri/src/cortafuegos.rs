//! Permisos de entrada del listener de NB Mesh y del descubrimiento mDNS.

use std::ops::RangeInclusive;
use std::path::Path;
use std::process::{Command, Stdio};

use serde::Serialize;

/// Lo que se sabe de un servicio frente al cortafuegos.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum EstadoRed {
    /// El cortafuegos lo deja pasar.
    Abierto,
    /// El cortafuegos lo bloquea: desde fuera no se llega.
    Bloqueado,
    /// No hay cortafuegos activo que lo impida.
    SinCortafuegos,
    /// No se pudo saber (las reglas no se pueden leer sin ser administrador).
    Desconocido,
}

/// Los permisos de red, para Ajustes > Permisos y los avisos de Dispositivos.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PermisosRed {
    /// `ufw`, `firewalld`, `windows`, `macos`, o `null` si no hay.
    pub cortafuegos: Option<String>,
    pub mesh: EstadoRed,
    /// Si NB Hub puede pedir al sistema que los abra.
    pub se_puede_pedir: bool,
}

/// Ejecuta un programa del sistema por su ruta y devuelve si acabó bien y lo que
/// escribió. Sin ventana de consola en Windows.
fn ejecutar(programa: &Path, argumentos: &[&str]) -> Option<(bool, String)> {
    let mut c = Command::new(programa);
    c.args(argumentos)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt as _;
        // CREATE_NO_WINDOW: que no parpadee una consola al comprobar.
        c.creation_flags(0x0800_0000);
    }
    let salida = c.output().ok()?;
    Some((
        salida.status.success(),
        String::from_utf8_lossy(&salida.stdout).into_owned(),
    ))
}

/// Si la unión de rangos `permitidos` cubre entero `buscado`.
fn cubre(permitidos: &[RangeInclusive<u16>], buscado: &RangeInclusive<u16>) -> bool {
    let mut siguiente = u32::from(*buscado.start());
    let fin = u32::from(*buscado.end());
    loop {
        if siguiente > fin {
            return true;
        }
        let Some(r) = permitidos
            .iter()
            .filter(|r| u32::from(*r.start()) <= siguiente && siguiente <= u32::from(*r.end()))
            .max_by_key(|r| *r.end())
        else {
            return false;
        };
        siguiente = u32::from(*r.end()) + 1;
    }
}

// --- Linux: ufw y firewalld --------------------------------------------------------------

/// Las reglas de entrada de `ufw` que dejan pasar un protocolo desde cualquier
/// origen y por cualquier interfaz, sacadas de las líneas `### tuple ###` de
/// `user.rules` (legible sin ser administrador).
fn reglas_ufw(
    texto: &str,
    protocolo: &str,
    ip: Option<std::net::IpAddr>,
) -> Vec<RangeInclusive<u16>> {
    let mut rangos = Vec::new();
    for linea in texto.lines() {
        let Some(tupla) = linea.strip_prefix("### tuple ### ") else {
            continue;
        };
        let campos: Vec<&str> = tupla.split_whitespace().collect();
        // allow <proto> <dport> <dst> <sport> <src> [aplicación...] <dirección>
        let (Some(&accion), Some(&proto), Some(&dport), Some(&origen), Some(&direccion)) = (
            campos.first(),
            campos.get(1),
            campos.get(2),
            campos.get(5),
            campos
                .iter()
                .rev()
                .find(|campo| !campo.starts_with("comment=")),
        ) else {
            continue;
        };
        let origen_abierto = origen == "0.0.0.0/0"
            || origen == "::/0"
            || ip.is_some_and(|ip| incluye_ipv4(origen, ip));
        if accion != "allow"
            || direccion != "in"
            || !origen_abierto
            || !(proto == protocolo || proto == "any")
        {
            continue;
        }
        if dport == "any" {
            rangos.push(0..=u16::MAX);
            continue;
        }
        for parte in dport.split(',') {
            let mut extremos = parte.split(':');
            let desde = extremos.next().and_then(|p| p.parse::<u16>().ok());
            let hasta = extremos.next().and_then(|p| p.parse::<u16>().ok());
            match (desde, hasta) {
                (Some(a), Some(b)) => rangos.push(a..=b),
                (Some(a), None) => rangos.push(a..=a),
                _ => {}
            }
        }
    }
    rangos
}

fn incluye_ipv4(cidr: &str, ip: std::net::IpAddr) -> bool {
    let std::net::IpAddr::V4(ip) = ip else {
        return false;
    };
    let Some((red, prefijo)) = cidr.split_once('/') else {
        return false;
    };
    let (Ok(red), Ok(prefijo)) = (red.parse::<std::net::Ipv4Addr>(), prefijo.parse::<u32>()) else {
        return false;
    };
    if prefijo > 32 {
        return false;
    }
    let mascara = u32::MAX.checked_shl(32 - prefijo).unwrap_or(0);
    (u32::from(red) & mascara) == (u32::from(ip) & mascara)
}

const UFW: [&str; 2] = ["/usr/sbin/ufw", "/usr/bin/ufw"];
const FIREWALL_CMD: &str = "/usr/bin/firewall-cmd";

fn ufw_activo() -> bool {
    UFW.iter().any(|r| Path::new(r).is_file())
        && std::fs::read_to_string("/etc/ufw/ufw.conf").is_ok_and(|c| {
            c.lines()
                .any(|l| l.trim().eq_ignore_ascii_case("ENABLED=yes"))
        })
}

/// La política de entrada por defecto de `ufw` deja pasar todo.
fn ufw_acepta_por_defecto() -> bool {
    std::fs::read_to_string("/etc/default/ufw").is_ok_and(|c| {
        c.lines().any(|l| {
            l.trim()
                .eq_ignore_ascii_case("DEFAULT_INPUT_POLICY=\"ACCEPT\"")
        })
    })
}

const MDNS: u16 = 5353;

fn firewalld_activo() -> bool {
    ejecutar(Path::new(FIREWALL_CMD), &["--state"])
        .is_some_and(|(ok, salida)| ok && salida.trim() == "running")
}

fn estado_reglas(abierto: bool) -> EstadoRed {
    if abierto {
        EstadoRed::Abierto
    } else {
        EstadoRed::Bloqueado
    }
}

fn comprobar_linux(puerto: u16, ip: Option<std::net::IpAddr>) -> PermisosRed {
    let (cortafuegos, mesh) = if ufw_activo() {
        let estado = if ufw_acepta_por_defecto() {
            EstadoRed::Abierto
        } else if let Ok(reglas) = std::fs::read_to_string("/etc/ufw/user.rules") {
            estado_reglas(
                cubre(&reglas_ufw(&reglas, "tcp", ip), &(puerto..=puerto))
                    && cubre(&reglas_ufw(&reglas, "udp", ip), &(MDNS..=MDNS)),
            )
        } else {
            EstadoRed::Desconocido
        };
        (Some("ufw"), estado)
    } else if firewalld_activo() {
        let consultar = |puerto, protocolo| {
            ejecutar(
                Path::new(FIREWALL_CMD),
                &[&format!("--query-port={puerto}/{protocolo}")],
            )
            .and_then(|(_, texto)| match texto.trim() {
                "yes" => Some(true),
                "no" => Some(false),
                _ => None,
            })
        };
        let estado = match (consultar(puerto, "tcp"), consultar(MDNS, "udp")) {
            (Some(tcp), Some(udp)) => estado_reglas(tcp && udp),
            _ => EstadoRed::Desconocido,
        };
        (Some("firewalld"), estado)
    } else {
        (None, EstadoRed::SinCortafuegos)
    };
    PermisosRed {
        cortafuegos: cortafuegos.map(str::to_owned),
        mesh,
        se_puede_pedir: cortafuegos.is_some() && Path::new("/usr/bin/pkexec").is_file(),
    }
}

fn pedir_linux(puerto: u16) -> bool {
    let guion = if ufw_activo() {
        let Some(ufw) = UFW.iter().find(|ruta| Path::new(ruta).is_file()) else {
            return false;
        };
        format!(
            "{ufw} allow {puerto}/tcp comment 'NB Hub Mesh' && {ufw} allow {MDNS}/udp comment 'NB Hub mDNS'"
        )
    } else if firewalld_activo() {
        format!(
            "{FIREWALL_CMD} --permanent --add-port={puerto}/tcp --add-port={MDNS}/udp && {FIREWALL_CMD} --reload"
        )
    } else {
        return true;
    };
    ejecutar(Path::new("/usr/bin/pkexec"), &["/bin/sh", "-c", &guion]).is_some_and(|(ok, _)| ok)
}

// --- Windows -----------------------------------------------------------------------------

const POWERSHELL: &str = r"C:\Windows\System32\WindowsPowerShell\v1.0\powershell.exe";

/// Base64 de UTF-16LE: lo que espera `-EncodedCommand`, y así ninguna comilla de la
/// ruta del programa rompe la orden.
fn codificar_powershell(guion: &str) -> String {
    const ALFABETO: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let bytes: Vec<u8> = guion.encode_utf16().flat_map(u16::to_le_bytes).collect();
    let mut s = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for trozo in bytes.chunks(3) {
        let b = [
            trozo[0],
            trozo.get(1).copied().unwrap_or(0),
            trozo.get(2).copied().unwrap_or(0),
        ];
        let n = (u32::from(b[0]) << 16) | (u32::from(b[1]) << 8) | u32::from(b[2]);
        for (i, desplazamiento) in [18, 12, 6, 0].into_iter().enumerate() {
            if i <= trozo.len() {
                s.push(char::from(ALFABETO[((n >> desplazamiento) & 63) as usize]));
            } else {
                s.push('=');
            }
        }
    }
    s
}

fn programa_actual() -> Option<String> {
    std::env::current_exe().ok().map(|p| {
        p.with_file_name("nb-service.exe")
            .to_string_lossy()
            .replace('\'', "''")
    })
}

fn comprobar_windows() -> PermisosRed {
    let desconocido = PermisosRed {
        cortafuegos: Some("windows".into()),
        mesh: EstadoRed::Desconocido,
        se_puede_pedir: true,
    };
    let Some(programa) = programa_actual() else {
        return desconocido;
    };
    // Una línea por cosa: si el cortafuegos está activo en algún perfil, y la
    // acción de cada regla de entrada activa para este programa.
    let guion = format!(
        "$a = @(Get-NetFirewallProfile | Where-Object Enabled).Count; \"activo:$a\"; \
         Get-NetFirewallApplicationFilter -Program '{programa}' -ErrorAction SilentlyContinue | \
         Get-NetFirewallRule | Where-Object {{ $_.Direction -eq 'Inbound' -and $_.Enabled -eq 'True' }} | \
         ForEach-Object {{ \"regla:$($_.Action)\" }}"
    );
    let Some((true, salida)) = ejecutar(
        Path::new(POWERSHELL),
        &[
            "-NoProfile",
            "-NonInteractive",
            "-EncodedCommand",
            &codificar_powershell(&guion),
        ],
    ) else {
        return desconocido;
    };
    let activo = salida
        .lines()
        .find_map(|l| l.trim().strip_prefix("activo:"))
        .and_then(|n| n.parse::<u32>().ok())
        .unwrap_or(1)
        > 0;
    if !activo {
        return PermisosRed {
            cortafuegos: None,
            mesh: EstadoRed::SinCortafuegos,
            se_puede_pedir: false,
        };
    }
    // Un "Bloquear" gana a cualquier "Permitir": es lo que deja Windows al decir
    // que no a su aviso.
    let acciones: Vec<&str> = salida
        .lines()
        .filter_map(|l| l.trim().strip_prefix("regla:"))
        .collect();
    let estado = if acciones.iter().any(|a| a.eq_ignore_ascii_case("Block")) {
        EstadoRed::Bloqueado
    } else if acciones.iter().any(|a| a.eq_ignore_ascii_case("Allow")) {
        EstadoRed::Abierto
    } else {
        EstadoRed::Bloqueado
    };
    PermisosRed {
        cortafuegos: Some("windows".into()),
        mesh: estado,
        se_puede_pedir: true,
    }
}

fn pedir_windows(puerto: u16) -> bool {
    let Some(programa) = programa_actual() else {
        return false;
    };
    let elevado = format!(
        "$ErrorActionPreference = 'Stop'; \
         Get-NetFirewallRule -DisplayName 'NB Hub Mesh TCP','NB Hub mDNS' -ErrorAction SilentlyContinue | Remove-NetFirewallRule; \
         New-NetFirewallRule -DisplayName 'NB Hub Mesh TCP' -Direction Inbound -Program '{programa}' -Action Allow -Protocol TCP -LocalPort {puerto} -RemoteAddress LocalSubnet -Profile Any | Out-Null; \
         New-NetFirewallRule -DisplayName 'NB Hub mDNS' -Direction Inbound -Program '{programa}' -Action Allow -Protocol UDP -LocalPort {MDNS} -RemoteAddress LocalSubnet -Profile Any | Out-Null"
    );
    let lanzar = format!(
        "$p = Start-Process -FilePath '{POWERSHELL}' -Verb RunAs -Wait -PassThru -WindowStyle Hidden \
         -ArgumentList '-NoProfile','-NonInteractive','-EncodedCommand','{}'; exit $p.ExitCode",
        codificar_powershell(&elevado)
    );
    ejecutar(
        Path::new(POWERSHELL),
        &[
            "-NoProfile",
            "-NonInteractive",
            "-EncodedCommand",
            &codificar_powershell(&lanzar),
        ],
    )
    .is_some_and(|(ok, _)| ok)
}

// --- macOS ---------------------------------------------------------------------------------

const SOCKETFILTERFW: &str = "/usr/libexec/ApplicationFirewall/socketfilterfw";

fn aplicacion_macos() -> Option<String> {
    let exe = std::env::current_exe().ok()?;
    Some(
        exe.with_file_name("nb-service")
            .to_string_lossy()
            .into_owned(),
    )
}

fn comprobar_macos() -> PermisosRed {
    let fw = Path::new(SOCKETFILTERFW);
    let activo = ejecutar(fw, &["--getglobalstate"])
        .is_some_and(|(_, s)| s.contains("enabled") || s.contains("State = 1"));
    if !activo {
        return PermisosRed {
            cortafuegos: None,
            mesh: EstadoRed::SinCortafuegos,
            se_puede_pedir: false,
        };
    }
    let estado = aplicacion_macos()
        .and_then(|app| ejecutar(fw, &["--getappblocked", &app]))
        .map_or(EstadoRed::Desconocido, |(_, s)| {
            if s.contains("permitted") {
                EstadoRed::Abierto
            } else if s.contains("blocked") {
                EstadoRed::Bloqueado
            } else {
                EstadoRed::Desconocido
            }
        });
    PermisosRed {
        cortafuegos: Some("macos".into()),
        mesh: estado,
        se_puede_pedir: true,
    }
}

fn pedir_macos() -> bool {
    let Some(app) = aplicacion_macos() else {
        return false;
    };
    let ruta = app.replace('\\', "\\\\").replace('"', "\\\"");
    let guion = format!(
        "set servicio to quoted form of \"{ruta}\"\ndo shell script (\"{SOCKETFILTERFW} --add \" & servicio & \" && {SOCKETFILTERFW} --unblockapp \" & servicio) with administrator privileges"
    );
    ejecutar(Path::new("/usr/bin/osascript"), &["-e", &guion]).is_some_and(|(ok, _)| ok)
}

/// Informa si el cortafuegos del equipo deja entrar conexiones Mesh.
///
/// # Errors
/// Devuelve un código estable si el Mesh no está activo o la comprobación falla.
#[tauri::command]
pub async fn red_permisos(
    app: tauri::AppHandle,
    state: crate::runtime::Shared<'_>,
) -> Result<PermisosRed, &'static str> {
    let (puerto, ip) = direccion_mesh(app, state).await?;
    tokio::task::spawn_blocking(move || comprobar(puerto, ip))
        .await
        .map_err(|_| "MESH_FIREWALL_FAILED")
}

/// Pide al sistema, con confirmación de la persona, abrir el puerto Mesh.
///
/// Devuelve si la regla quedó aplicada.
///
/// # Errors
/// Devuelve un código estable si el Mesh no está activo o la petición falla.
#[tauri::command]
pub async fn red_permitir(
    app: tauri::AppHandle,
    state: crate::runtime::Shared<'_>,
) -> Result<bool, &'static str> {
    let (puerto, _) = direccion_mesh(app, state).await?;
    tokio::task::spawn_blocking(move || {
        if cfg!(target_os = "linux") {
            pedir_linux(puerto)
        } else if cfg!(target_os = "windows") {
            pedir_windows(puerto)
        } else if cfg!(target_os = "macos") {
            pedir_macos()
        } else {
            false
        }
    })
    .await
    .map_err(|_| "MESH_FIREWALL_FAILED")
}

async fn direccion_mesh(
    app: tauri::AppHandle,
    state: crate::runtime::Shared<'_>,
) -> Result<(u16, Option<std::net::IpAddr>), &'static str> {
    use nb_protocol::mesh::{MeshCommand, MeshReply};
    let respuesta = crate::runtime::mesh_command(app, state, MeshCommand::Status).await?;
    if let MeshReply::Status(estado) = respuesta {
        Ok(estado
            .listen_address
            .and_then(|direccion| direccion.parse::<std::net::SocketAddr>().ok())
            .map_or((47830, None), |direccion| {
                (direccion.port(), Some(direccion.ip()))
            }))
    } else {
        Err("MESH_FIREWALL_FAILED")
    }
}

fn comprobar(puerto: u16, ip: Option<std::net::IpAddr>) -> PermisosRed {
    if cfg!(target_os = "linux") {
        comprobar_linux(puerto, ip)
    } else if cfg!(target_os = "windows") {
        comprobar_windows()
    } else if cfg!(target_os = "macos") {
        comprobar_macos()
    } else {
        PermisosRed {
            cortafuegos: None,
            mesh: EstadoRed::Desconocido,
            se_puede_pedir: false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{cubre, reglas_ufw};

    #[test]
    fn acepta_mesh_desde_la_subred_de_la_interfaz() {
        let reglas = "### tuple ### allow tcp 47830 0.0.0.0/0 any 192.168.50.0/24 in comment=Mesh\n\
                      ### tuple ### allow udp 5353 0.0.0.0/0 any 0.0.0.0/0 in";
        let lan = Some("192.168.50.119".parse().unwrap());
        let puente = Some("192.168.122.1".parse().unwrap());

        assert!(cubre(&reglas_ufw(reglas, "tcp", lan), &(47830..=47830)));
        assert!(cubre(&reglas_ufw(reglas, "udp", lan), &(5353..=5353)));
        assert!(!cubre(&reglas_ufw(reglas, "tcp", puente), &(47830..=47830)));
    }

    #[test]
    fn descarta_reglas_de_salida_y_rechazos() {
        let reglas = "### tuple ### allow tcp 47830 0.0.0.0/0 any 0.0.0.0/0 out\n\
                      ### tuple ### deny tcp 47830 0.0.0.0/0 any 0.0.0.0/0 in";

        assert!(reglas_ufw(reglas, "tcp", None).is_empty());
    }
}
