//! Ensayos aislados de desktop; las respuestas de fixtures no se anuncian como capacidades reales.

use super::*;
struct Fixture(PathBuf);
impl Fixture {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!(
            "nb-discovery-{}",
            String::from(nb_protocol::local::new_session().unwrap())
        ));
        std::fs::create_dir(&path).unwrap();
        Self(path)
    }
    #[cfg(unix)]
    fn executable(&self, relative: &str) -> PathBuf {
        let path = self.0.join(relative);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, b"fixture - never executed").unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o700)).unwrap();
        }
        path
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
#[test]
fn planes_de_cada_sistema_son_acotados_y_solo_incluyen_apps_soportadas() {
    let root = PathBuf::from("/fixture");
    let plans = [
        Plan::linux(vec![root.join("bin")], vec![], vec![root.join("opt")]),
        Plan::macos(vec![root.join("Applications")]),
        Plan::windows(vec![root.join("Programs")]),
    ];
    for plan in plans {
        assert!(plan.fixed.len() <= 32);
        assert!(plan.fixed.iter().all(|c| supported(c.id)));
    }
    assert!(
        Plan::macos(vec![root.clone()])
            .fixed
            .iter()
            .any(|c| c.path == root.join("NB Books.app/Contents/MacOS/nb-books"))
    );
    assert!(
        Plan::windows(vec![root.clone()])
            .fixed
            .iter()
            .any(|c| c.path == root.join("NB Sound/nb-sound.exe"))
    );
    assert!(!supported("nb.capital"));
}
#[cfg(unix)]
#[test]
fn detecta_ejecutable_desktop_y_appimage_sin_ejecutarlos_y_deduplica_symlinks() {
    use std::os::unix::fs::symlink;
    let f = Fixture::new();
    let sound = f.executable("bin/nb-sound");
    std::fs::create_dir_all(f.0.join("desktop")).unwrap();
    std::fs::create_dir_all(f.0.join("links")).unwrap();
    symlink(&sound, f.0.join("links/nb-sound")).unwrap();
    let books = f.executable("independent/nb-books");
    std::fs::write(
        f.0.join("desktop/NB Books.desktop"),
        format!(
            "[Desktop Entry]\nType=Application\nName=NB Books\nExec=\"{}\" %U\n",
            books.display()
        ),
    )
    .unwrap();
    f.executable("portable/NB.Sound_1.0.0_amd64.AppImage");
    let plan = Plan::linux(
        vec![f.0.join("bin"), f.0.join("links")],
        vec![f.0.join("desktop")],
        vec![f.0.join("portable")],
    );
    let snapshot = scan(&plan);
    assert_eq!(snapshot.candidates["nb.sound"].len(), 2);
    assert_eq!(snapshot.candidates["nb.books"][0].source, Source::Desktop);
    assert!(!snapshot.candidates.contains_key("nb.selfcare"));
    assert!(!snapshot.limited);
}
#[test]
fn desktop_no_es_shell_y_rechaza_identidad_ambigua_argumentos_y_entradas_ocultas() {
    let prefix = "[Desktop Entry]\nType=Application\nName=NB Sound\n";
    for exec in [
        "sh -c /usr/bin/nb-sound",
        "/usr/bin/nb-sound --delete-all",
        "$HOME/nb-sound",
        "/tmp/not-sound",
        "\"/tmp/nb-sound\" %X",
    ] {
        assert!(
            desktop_exec(
                &format!("{prefix}Exec={exec}"),
                "nb.sound",
                "NB Sound",
                "nb-sound",
                &[]
            )
            .is_none()
        );
    }
    for extra in ["Hidden=true", "Terminal=true", "Exec=/tmp/nb-sound"] {
        assert!(
            desktop_exec(
                &format!("{prefix}Exec=/tmp/nb-sound\n{extra}"),
                "nb.sound",
                "NB Sound",
                "nb-sound",
                &[]
            )
            .is_none()
        );
    }
    #[cfg(unix)]
    assert_eq!(
        desktop_exec(
            &format!("{prefix}Exec=\"/tmp/with space/nb-sound\" %U"),
            "nb.sound",
            "NB Sound",
            "nb-sound",
            &[]
        ),
        Some(PathBuf::from("/tmp/with space/nb-sound"))
    );
}
#[cfg(unix)]
#[test]
fn cambios_reales_de_archivos_se_reflejan_y_un_binario_sin_permiso_no_cuenta() {
    use std::os::unix::fs::PermissionsExt;
    let f = Fixture::new();
    let plan = Plan::linux(vec![f.0.join("bin")], vec![], vec![]);
    assert!(scan(&plan).candidates.is_empty());
    let exe = f.executable("bin/nb-selfcare");
    assert_eq!(scan(&plan).candidates["nb.selfcare"].len(), 1);
    std::fs::set_permissions(&exe, std::fs::Permissions::from_mode(0o600)).unwrap();
    assert!(scan(&plan).candidates.is_empty());
    std::fs::remove_file(exe).unwrap();
    assert!(scan(&plan).candidates.is_empty());
}
#[test]
fn limita_lecturas_de_desktop_y_no_recorre_subarboles() {
    let f = Fixture::new();
    std::fs::create_dir_all(f.0.join("desktop/deep")).unwrap();
    std::fs::write(
        f.0.join("desktop/NB Sound.desktop"),
        vec![b'x'; MAX_DESKTOP_BYTES as usize + 1],
    )
    .unwrap();
    let plan = Plan::linux(vec![], vec![f.0.join("desktop")], vec![]);
    let result = scan(&plan);
    assert!(result.limited);
    assert!(result.candidates.is_empty());
}
#[cfg(unix)]
#[test]
fn prioriza_binarios_de_usuario_antes_que_rutas_del_sistema() {
    use std::os::unix::fs::symlink;
    let f = Fixture::new();
    let user_real = f.executable("home/.local/opt/nb-sound/usr/bin/nb-sound");
    std::fs::create_dir_all(f.0.join("home/.local/bin")).unwrap();
    symlink(&user_real, f.0.join("home/.local/bin/nb-sound")).unwrap();
    let sys_bin = f.executable("usr/bin/nb-sound");
    let plan = Plan::linux(
        vec![f.0.join("home/.local/bin"), f.0.join("usr/bin")],
        vec![],
        vec![f.0.join("home/.local/opt")],
    );
    let result = scan(&plan);
    let cands = &result.candidates["nb.sound"];
    assert_eq!(cands[0].path, user_real.canonicalize().unwrap());
    assert_eq!(cands[1].path, sys_bin.canonicalize().unwrap());
}
