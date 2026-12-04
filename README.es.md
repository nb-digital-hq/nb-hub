# NB Hub

<p align="center">
  <img src="docs/assets/branding/NB_Hub.svg" alt="NB Hub" width="112" height="112">
</p>

<p align="center">
  <strong>El centro de escritorio de NB Digital. En tu equipo, bajo tu control.</strong>
</p>

<p align="center">
  <a href="README.md">English</a> · <strong>Español</strong>
</p>

---

## En pocas palabras

NB Hub es el centro de escritorio gratuito y de código abierto de NB Digital. Coordina la
instalación administrada por usuario, actualizaciones verificadas con firma editorial, recursos de
modelos IA compartidos, vinculación local entre dispositivos mediante NB Mesh, respaldos cifrados y
permisos explícitos entre aplicaciones, dejando siempre los datos y reglas en manos de cada
aplicación. Funciona localmente **sin cuenta** y **sin telemetría**.

## Funciones

| Área | Qué tienes |
| --- | --- |
| **Aplicaciones** | Resumen real de la suite, filtros dinámicos precalculados, detección local acotada, selección manual de ejecutable e instalación, pausa, actualización y retirada por usuario |
| **Conexiones** | Servicio local supervisado mediante sockets Unix y Named Pipes, autorización persistente con **NB Sound** entre reinicios y sincronización bidireccional de copias de seguridad |
| **NB Mesh** | Vinculación local TLS 1.3 y Ed25519 con nombre inicial desde el sistema operativo, invitaciones QR o manuales, verificación SAS bilateral y revocación persistente |
| **Modelos IA** | Almacén compartido local con verificación de firma editorial y controles de descarga o pausa |
| **Respaldos** | Custodia local de Llave Soberana BIP-39 en llavero nativo y contenedores `.nbbackup` cifrados y autenticados sin conexión |
| **NB Cloud / NB Turbo** | Estimaciones locales previas y cola local; los servicios remotos permanecen desconectados |
| **Interfaz** | Español, inglés y portugués al instante; lenguajes Material, Cupertino y Fluent, 100 temas oficiales, cinco tipografías locales y escalado nativo `75%`–`150%` |

## Garantías de privacidad

Respaldadas por contratos de arquitectura y comprobaciones automáticas en código; detalle en
[PRIVACY.md](PRIVACY.md) y [auditoría](docs/audit/README.md).

- **Sin telemetría.** Ni analítica, ni informes automáticos de fallos, ni medición de uso.
- **Aislamiento por aplicación.** NB Hub no lee bases privadas de otras aplicaciones ni concede permisos por detectar un ejecutable.
- **Red bajo solicitud explícita.** Abrir NB Hub no realiza consultas remotas; solo accede a la red cuando solicitas buscar actualizaciones, descargar un paquete o verificar un catálogo.
- **Custodia en tu llavero.** Las identidades de dispositivo y la Llave Soberana permanecen en el llavero del sistema operativo.

## Capturas y video

[![NB Hub 1.0 en funcionamiento](docs/assets/screenshots/es/demo-poster.webp)](docs/assets/video/nb-hub-demo-es.mp4)

*Recorrido breve grabado de la aplicación ([MP4](docs/assets/video/nb-hub-demo-es.mp4)).*

| Aplicaciones | Conexiones y NB Mesh | Modelos IA compartidos |
| --- | --- | --- |
| ![Hub de aplicaciones con filtros dinámicos y saludo local](docs/assets/screenshots/es/aplicaciones.webp) | ![Conexiones: este equipo, las apps vinculadas y la configuración de NB Mesh](docs/assets/screenshots/es/conexiones.webp) | ![Recursos compartidos para modelos IA verificados](docs/assets/screenshots/es/recursos-modelos.webp) |

| Respaldos y Llave Soberana | NB Cloud / NB Turbo | Apariencia |
| --- | --- | --- |
| ![Llave Soberana BIP-39 y contenedores locales .nbbackup](docs/assets/screenshots/es/recursos-respaldos.webp) | ![Estimación previa y cola local sin conexión remota](docs/assets/screenshots/es/recursos-nube.webp) | ![Ajustes de apariencia con lenguajes, 100 temas y tipografías](docs/assets/screenshots/es/ajustes.webp) |

| Perfil |
| --- |
| ![Vista de perfil con nombre visible y foto, separada de Ajustes](docs/assets/screenshots/es/perfil.webp) |

El perfil demostrativo y los nombres mostrados en estas capturas son ficticios y no contienen datos personales.

## Instalación

Descarga el paquete correspondiente desde la
[página de publicaciones](https://github.com/nb-digital-hq/nb-hub/releases)
y compruébalo con `hub-release.json` y `hub-release.json.sig` mediante `nbctl hub-release verify` y la clave pública [distribution/hub.pub](distribution/hub.pub).

| Sistema | Paquete |
| --- | --- |
| Debian, Ubuntu y derivados | `.deb` |
| Fedora, openSUSE y derivados | `.rpm` |
| Arch y otras distribuciones | `.tar.gz` (usa WebKitGTK del sistema) |
| Portable sin instalación | AppImage |
| Windows 10 y 11 | `-setup.exe` o `.msi` |
| macOS con Apple Silicon | `.dmg` / `.app.tar.gz` |

Linux es la plataforma verificada en equipo real. Los paquetes de Windows y macOS se compilan y firman en CI **sin haberse probado en hardware físico** y no incluyen firma comercial de Microsoft ni Apple.

## Verificar y compilar

Requiere Rust 1.98+, Node 22.18+, pnpm 11 y las bibliotecas de escritorio de Tauri por plataforma.

```bash
pnpm --dir apps/desktop install --frozen-lockfile
node scripts/verify.mjs
RUSTDOCFLAGS="-D warnings" cargo doc --locked --no-deps --workspace
node scripts/build-preview.mjs
./scripts/open-preview.sh
```

## Documentación

Entrada unificada: [docs/README.md](docs/README.md).

| Si quieres... | Consulta |
| --- | --- |
| Usar la aplicación | [Guía de uso](docs/user/README.md) |
| Conocer la arquitectura | [Arquitectura](docs/architecture/README.md) |
| Revisar decisiones técnicas | [Índice ADR](docs/adr/README.md) |
| Consultar auditoría y pruebas | [Auditoría](docs/audit/README.md) |
| Desarrollar o contribuir | [CONTRIBUTING.md](CONTRIBUTING.md) y [Desarrollo](docs/developer/README.md) |

## Licencia

NB Hub se distribuye bajo la licencia [Apache-2.0](LICENSE). Consulta [NOTICE](NOTICE) y
[THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md) para atribuciones completas y fronteras de marca.
