//! Inventario de ejecutables. Solo metadatos públicos del SO; nunca datos privados de apps.
use notify::{RecursiveMode, Watcher};
use serde::Serialize;
use std::{
    collections::{BTreeMap, BTreeSet},
    io::Read,
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant},
};
use tauri::{Emitter, Manager};

/// Apps con rutas de escritorio admitidas; las próximas no se inventan como instalables.
pub const APPS: [(&str, &str, &str); 3] = [
    ("nb.sound", "NB Sound", "nb-sound"),
    ("nb.books", "NB Books", "nb-books"),
    ("nb.selfcare", "NB SelfCare", "nb-selfcare"),
];
const MAX_ENTRIES: usize = 2048;
const MAX_DESKTOP_BYTES: u64 = 64 * 1024;
const RECONCILE: Duration = Duration::from_secs(60);
const DEBOUNCE: Duration = Duration::from_millis(750);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
/// Procedencia pública o selección explícita de un ejecutable detectado.
pub enum Source {
    #[cfg_attr(target_os = "macos", allow(dead_code))]
    Standard,
    Desktop,
    Appimage,
    #[cfg(any(target_os = "macos", test))]
    Bundle,
    #[cfg(windows)]
    Registry,
    Manual,
    Managed,
}
#[derive(Clone, Debug, PartialEq, Eq)]
/// Candidato comprobado de binario, distinto de permiso para acceder a datos.
pub struct Candidate {
    pub id: &'static str,
    pub path: PathBuf,
    pub source: Source,
}
#[derive(Clone, Default, Debug, PartialEq, Eq)]
/// Inventario con revisión para rechazar selecciones hechas sobre un estado obsoleto.
pub struct Snapshot {
    pub candidates: BTreeMap<&'static str, Vec<Candidate>>,
    pub limited: bool,
    pub watching: bool,
    pub ready: bool,
    pub revision: u64,
}
#[derive(Clone, Debug)]
/// Ubicaciones públicas acotadas que puede revisar el descubrimiento.
pub struct Plan {
    pub fixed: Vec<Candidate>,
    pub desktop: Vec<PathBuf>,
    pub portable: Vec<PathBuf>,
}
impl Plan {
    /// Construye el plan real de esta plataforma sin recorrer todo el disco.
    pub fn system() -> Self {
        #[cfg(all(debug_assertions, target_os = "linux"))]
        if let Some(root) = std::env::var_os("NB_HUB_DISCOVERY_QA_ROOT") {
            let root = PathBuf::from(root);
            return Self::linux(
                vec![root.join("bin")],
                vec![root.join("applications")],
                vec![root.join("Applications")],
            );
        }
        let home =
            std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" }).map(PathBuf::from);
        #[cfg(target_os = "linux")]
        {
            let mut desktop = vec![
                std::env::var_os("XDG_DATA_HOME")
                    .map(PathBuf::from)
                    .or_else(|| home.as_ref().map(|p| p.join(".local/share")))
                    .unwrap_or_default()
                    .join("applications"),
            ];
            let dirs = std::env::var_os("XDG_DATA_DIRS")
                .unwrap_or_else(|| "/usr/local/share:/usr/share".into());
            desktop.extend(
                std::env::split_paths(&dirs)
                    .filter(|p| p.is_absolute())
                    .take(16)
                    .map(|p| p.join("applications")),
            );
            let mut binary = Vec::new();
            let mut portable = Vec::new();
            if let Some(home) = &home {
                binary.push(home.join(".local/bin"));
                portable.extend([home.join("Applications"), home.join(".local/opt")]);
            }
            binary.extend([PathBuf::from("/usr/local/bin"), PathBuf::from("/usr/bin")]);
            portable.push(PathBuf::from("/opt"));
            let mut plan = Plan {
                fixed: Vec::new(),
                desktop,
                portable: portable.clone(),
            };
            if let Some(home) = home {
                for (id, _, binary) in APPS {
                    for suffix in [
                        format!(".local/opt/{binary}/bin/{binary}"),
                        format!(".local/opt/{binary}/usr/bin/{binary}"),
                        format!(".local/share/{binary}/AppRun"),
                    ] {
                        plan.fixed.push(Candidate {
                            id,
                            path: home.join(suffix),
                            source: Source::Standard,
                        });
                    }
                }
            }
            plan.fixed
                .extend(Self::linux(binary, Vec::new(), portable).fixed);
            plan
        }
        #[cfg(target_os = "macos")]
        {
            let mut roots = vec![PathBuf::from("/Applications")];
            if let Some(home) = home {
                roots.push(home.join("Applications"));
            }
            Self::macos(roots)
        }
        #[cfg(windows)]
        {
            let roots = [
                "ProgramFiles",
                "ProgramFiles(x86)",
                "ProgramW6432",
                "LOCALAPPDATA",
            ]
            .into_iter()
            .filter_map(std::env::var_os)
            .map(PathBuf::from)
            .collect();
            let _ = home;
            Self::windows(roots)
        }
        #[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
        {
            let _ = home;
            Self {
                fixed: vec![],
                desktop: vec![],
                portable: vec![],
            }
        }
    }
    #[cfg(any(target_os = "linux", test))]
    /// Acota binarios y lanzadores públicos del escritorio Linux.
    pub fn linux(binary: Vec<PathBuf>, desktop: Vec<PathBuf>, portable: Vec<PathBuf>) -> Self {
        let mut fixed = Vec::new();
        for (id, name, executable) in APPS {
            for root in &binary {
                fixed.push(Candidate {
                    id,
                    path: root.join(executable),
                    source: Source::Standard,
                });
            }
            for root in &portable {
                for folder in [name.to_owned(), executable.to_owned()] {
                    for suffix in [
                        executable.to_owned(),
                        format!("bin/{executable}"),
                        format!("usr/bin/{executable}"),
                        "AppRun".to_owned(),
                    ] {
                        fixed.push(Candidate {
                            id,
                            path: root.join(&folder).join(suffix),
                            source: Source::Standard,
                        });
                    }
                }
            }
        }
        Self {
            fixed,
            desktop,
            portable,
        }
    }
    #[cfg(any(target_os = "macos", test))]
    /// Acota bundles y ubicaciones públicas de aplicaciones en macOS.
    pub fn macos(roots: Vec<PathBuf>) -> Self {
        let mut fixed = Vec::new();
        for (id, name, binary) in APPS {
            for root in &roots {
                for bundle in [
                    format!("{name}.app"),
                    format!("{}.app", name.replace(' ', ".")),
                    format!("{binary}.app"),
                ] {
                    fixed.push(Candidate {
                        id,
                        path: root.join(bundle).join("Contents/MacOS").join(binary),
                        source: Source::Bundle,
                    });
                }
            }
        }
        Self {
            fixed,
            desktop: vec![],
            portable: vec![],
        }
    }
    #[cfg(any(windows, test))]
    /// Acota ubicaciones y registro públicos admitidos para Windows.
    pub fn windows(roots: Vec<PathBuf>) -> Self {
        let mut fixed = Vec::new();
        for (id, name, binary) in APPS {
            for root in &roots {
                for folder in [
                    name.to_owned(),
                    binary.to_owned(),
                    format!("Programs/{name}"),
                    format!("Programs/{binary}"),
                ] {
                    fixed.push(Candidate {
                        id,
                        path: root.join(folder).join(format!("{binary}.exe")),
                        source: Source::Standard,
                    });
                }
            }
        }
        Self {
            fixed,
            desktop: vec![],
            portable: vec![],
        }
    }
}
/// Comprueba si una app tiene descubrimiento de escritorio implementado.
pub fn supported(id: &str) -> bool {
    APPS.iter().any(|a| a.0 == id)
}
/// Comprueba tipo y permisos del archivo antes de ofrecer abrirlo.
pub fn is_executable(path: &Path) -> bool {
    let Ok(metadata) = path.metadata() else {
        return false;
    };
    if !metadata.is_file() {
        return false;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        metadata.permissions().mode() & 0o111 != 0
    }
    #[cfg(windows)]
    {
        path.extension()
            .is_some_and(|s| s.eq_ignore_ascii_case("exe"))
    }
    #[cfg(not(any(unix, windows)))]
    {
        false
    }
}
fn normalized(value: &str) -> String {
    value
        .chars()
        .filter(char::is_ascii_alphanumeric)
        .flat_map(char::to_lowercase)
        .collect()
}
fn recognized_filename(name: &str, app: &str) -> bool {
    let name = normalized(name);
    let app = normalized(app);
    name.starts_with(&app)
        || name.starts_with(&format!("digital{app}"))
        || name.starts_with(&format!("com{app}"))
}
fn entries(root: &Path, limited: &mut bool) -> Vec<PathBuf> {
    let Ok(dir) = std::fs::read_dir(root) else {
        return vec![];
    };
    let mut result: Vec<_> = dir
        .take(MAX_ENTRIES + 1)
        .filter_map(Result::ok)
        .map(|e| e.path())
        .collect();
    if result.len() > MAX_ENTRIES {
        result.truncate(MAX_ENTRIES);
        *limited = true;
    }
    result.sort();
    result
}
/// Exec de .desktop no es shell. Se admite ejecutable directo y códigos de campo sin archivos.
/// Se rechazan wrappers, variables, argumentos estáticos y escapes ambiguos; nunca se ejecuta al detectar.
fn desktop_exec(
    text: &str,
    id: &'static str,
    expected_name: &str,
    binary: &str,
    search: &[PathBuf],
) -> Option<PathBuf> {
    let mut section = false;
    let mut fields = BTreeMap::new();
    for line in text.lines() {
        let line = line.trim();
        if line.starts_with('[') {
            section = line == "[Desktop Entry]";
            continue;
        }
        if section
            && !line.starts_with('#')
            && let Some((key, value)) = line.split_once('=')
            && fields.insert(key.trim(), value.trim()).is_some()
        {
            return None;
        }
    }
    if fields.get("Type") != Some(&"Application")
        || fields.get("Hidden") == Some(&"true")
        || fields.get("Terminal") == Some(&"true")
    {
        return None;
    }
    if normalized(fields.get("Name")?) != normalized(expected_name) {
        return None;
    }
    let exec = fields.get("Exec")?.trim();
    let (program, rest) = if let Some(quoted) = exec.strip_prefix('"') {
        let end = quoted.find('"')?;
        (&quoted[..end], quoted[end + 1..].trim())
    } else {
        exec.split_once(char::is_whitespace).unwrap_or((exec, ""))
    };
    if program.contains(['\\', '\n', '\r', '\0', '$', '`'])
        || !rest
            .split_whitespace()
            .all(|s| ["%f", "%F", "%u", "%U", "%i", "%c", "%k"].contains(&s))
    {
        return None;
    }
    let path = PathBuf::from(program);
    let filename = path.file_name()?.to_str()?;
    let appimage = filename.to_ascii_lowercase().ends_with(".appimage")
        && recognized_filename(filename, expected_name);
    let app_run = filename == "AppRun"
        && path.ancestors().skip(1).take(2).any(|p| {
            p.file_name()
                .is_some_and(|p| recognized_filename(&p.to_string_lossy(), expected_name))
        });
    if filename != binary && !appimage && !app_run {
        return None;
    }
    let _ = id;
    if path.is_absolute() {
        Some(path)
    } else if path.components().count() == 1 {
        search
            .iter()
            .map(|p| p.join(&path))
            .find(|p| is_executable(p))
    } else {
        None
    }
}
/// Revisa el plan acotado sin ejecutar candidatos ni abrir configuraciones privadas.
pub fn scan(plan: &Plan) -> Snapshot {
    let mut snapshot = Snapshot {
        ready: true,
        ..Snapshot::default()
    };
    let mut offered = plan.fixed.clone();
    #[cfg(windows)]
    offered.extend(registry::candidates(&mut snapshot.limited));
    let search: Vec<_> = plan
        .fixed
        .iter()
        .filter_map(|c| c.path.parent().map(Path::to_path_buf))
        .collect();
    for root in &plan.desktop {
        for entry in entries(root, &mut snapshot.limited) {
            if entry.extension().is_none_or(|e| e != "desktop") {
                continue;
            }
            let Some((id, name, binary)) = APPS.iter().find(|(_, name, _)| {
                recognized_filename(
                    &entry.file_name().unwrap_or_default().to_string_lossy(),
                    name,
                )
            }) else {
                continue;
            };
            if !std::fs::symlink_metadata(&entry).is_ok_and(|meta| meta.is_file()) {
                continue;
            }
            let Ok(file) = std::fs::File::open(&entry) else {
                continue;
            };
            let Ok(meta) = file.metadata() else {
                continue;
            };
            if !meta.is_file() || meta.len() > MAX_DESKTOP_BYTES {
                snapshot.limited = true;
                continue;
            }
            let mut text = String::new();
            if file
                .take(MAX_DESKTOP_BYTES + 1)
                .read_to_string(&mut text)
                .is_err()
                || text.len() as u64 > MAX_DESKTOP_BYTES
            {
                continue;
            }
            if let Some(path) = desktop_exec(&text, id, name, binary, &search) {
                offered.push(Candidate {
                    id,
                    path,
                    source: Source::Desktop,
                });
            }
        }
    }
    for root in &plan.portable {
        for entry in entries(root, &mut snapshot.limited) {
            if entry
                .extension()
                .is_none_or(|e| !e.eq_ignore_ascii_case("appimage"))
            {
                continue;
            }
            if let Some((id, _, _)) = APPS.iter().find(|(_, name, _)| {
                recognized_filename(
                    &entry.file_name().unwrap_or_default().to_string_lossy(),
                    name,
                )
            }) {
                offered.push(Candidate {
                    id,
                    path: entry,
                    source: Source::Appimage,
                });
            }
        }
    }
    for mut candidate in offered {
        if !is_executable(&candidate.path) {
            continue;
        }
        let Ok(path) = candidate.path.canonicalize() else {
            continue;
        };
        candidate.path = path;
        let candidates = snapshot.candidates.entry(candidate.id).or_default();
        if !candidates.iter().any(|c| c.path == candidate.path) {
            candidates.push(candidate);
        }
    }
    snapshot
}
fn watch_directories(plan: &Plan, snapshot: &Snapshot) -> BTreeSet<PathBuf> {
    let paths = plan
        .desktop
        .iter()
        .chain(&plan.portable)
        .cloned()
        .chain(
            plan.fixed
                .iter()
                .map(|c| c.path.parent().unwrap_or(&c.path).to_owned()),
        )
        .chain(
            snapshot
                .candidates
                .values()
                .flatten()
                .filter_map(|c| c.path.parent().map(Path::to_path_buf)),
        );
    paths
        .filter_map(|p| {
            p.ancestors()
                .take(4)
                .find(|p| p.is_dir())
                .map(Path::to_path_buf)
        })
        .take(96)
        .collect()
}
/// Inventario compartido con vigilancia agrupada de las ubicaciones permitidas.
pub struct Discovery {
    snapshot: Mutex<Snapshot>,
    dirty: Arc<AtomicBool>,
    plan: Plan,
    selected: Mutex<Vec<PathBuf>>,
}
impl Default for Discovery {
    fn default() -> Self {
        Self {
            snapshot: Mutex::new(Snapshot::default()),
            dirty: Arc::new(AtomicBool::new(true)),
            plan: Plan::system(),
            selected: Mutex::new(Vec::new()),
        }
    }
}
impl Discovery {
    /// Devuelve la revisión y candidatos confirmados por el último escaneo.
    pub fn snapshot(&self) -> Snapshot {
        self.snapshot.lock().map(|s| s.clone()).unwrap_or_default()
    }
    /// Observa las rutas elegidas explícitamente sin ampliar el barrido del sistema.
    pub fn watch_selected(&self, paths: Vec<PathBuf>) {
        if let Ok(mut current) = self.selected.lock()
            && *current != paths
        {
            *current = paths;
            self.invalidate();
        }
    }
    /// Marca el inventario para refresco sin lanzar un sondeo intensivo por cada evento.
    pub fn invalidate(&self) {
        self.dirty.store(true, Ordering::Release);
    }
}
/// Un trabajador y una bandera acotada: las ráfagas de eventos no forman una cola sin límite.
/// Reconciliación cada 60 s para eventos perdidos, directorios nuevos y registro Windows.
pub fn start(app: tauri::AppHandle) {
    std::thread::spawn(move || {
        let state = app.state::<Discovery>();
        let dirty = state.dirty.clone();
        let mut watcher =
            notify::recommended_watcher(move |event: notify::Result<notify::Event>| {
                if match event {
                    Ok(e) => !matches!(e.kind, notify::EventKind::Access(_)),
                    Err(_) => true,
                } {
                    dirty.store(true, Ordering::Release);
                }
            })
            .ok();
        let mut watched = BTreeSet::new();
        let mut last = Instant::now() - RECONCILE;
        loop {
            if last.elapsed() >= RECONCILE
                || (state.dirty.load(Ordering::Acquire) && last.elapsed() >= DEBOUNCE)
            {
                let triggered = state.dirty.swap(false, Ordering::AcqRel);
                let mut next = scan(&state.plan);
                let mut desired = watch_directories(&state.plan, &next);
                if let Ok(root) = app.path().app_local_data_dir() {
                    for id in ["", "nb.sound", "nb.books", "nb.selfcare"] {
                        let path = root.join("installations").join(id);
                        if let Some(parent) = path.ancestors().take(4).find(|p| p.is_dir()) {
                            desired.insert(parent.to_owned());
                        }
                    }
                }
                if let Ok(selected) = state.selected.lock() {
                    for path in selected.iter().filter_map(|p| p.parent()) {
                        if let Some(parent) = path.ancestors().take(4).find(|p| p.is_dir()) {
                            desired.insert(parent.to_owned());
                        }
                    }
                }
                let mut active = watched
                    .intersection(&desired)
                    .cloned()
                    .collect::<BTreeSet<_>>();
                if let Some(watcher) = &mut watcher {
                    for path in watched.difference(&desired) {
                        let _ = watcher.unwatch(path);
                    }
                    for path in desired.difference(&watched) {
                        if watcher.watch(path, RecursiveMode::NonRecursive).is_ok() {
                            active.insert(path.clone());
                        }
                    }
                }
                next.watching = watcher.is_some() && active.len() == desired.len();
                watched = active;
                let revision = if let Ok(mut current) = state.snapshot.lock() {
                    next.revision = current.revision;
                    let changed = next != *current;
                    // La revisión protege la elección del candidato, no la actividad de disco.
                    // Un recibo administrado puede invalidar la UI sin cambiar esos candidatos.
                    if next.candidates != current.candidates || !current.ready {
                        next.revision = current.revision.saturating_add(1);
                    }
                    if changed || triggered {
                        *current = next;
                        Some(current.revision)
                    } else {
                        None
                    }
                } else {
                    None
                };
                if let Some(revision) = revision {
                    let _ = app.emit("applications-changed", revision);
                }
                last = Instant::now();
            }
            std::thread::sleep(Duration::from_millis(250));
        }
    });
}

#[cfg(windows)]
mod registry;
#[cfg(test)]
mod tests;
