# Desarrollo y mapa del código

> **Estado:** Aplicable.

## Requisitos y comandos

Rust 1.98 o posterior, con Cargo, rustfmt y Clippy. Node 22.18+, pnpm 11 y bibliotecas de
desarrollo Tauri por plataforma. Instalar el frontend con
`pnpm --dir apps/desktop install --frozen-lockfile`.

Desde la raíz:

```bash
node scripts/verify.mjs
cargo run --locked -p nbctl -- ping
cargo run --locked -p nbctl -- capabilities
```

La verificación compila ambos ejecutables. Ejecutar solamente `cargo run -p nbctl` desde
un árbol sin compilar no construye el servicio vecino; hacerlo después de verificar o de
`cargo build --locked --workspace`.

Resultados esperados: `{"type":"pong"}` y `{"type":"capabilities","capabilities":[]}`.
Ese catálogo vacío corresponde al servicio nuevo sin registros. El escritorio registra cada
app tras su consentimiento y el servicio filtra sus capacidades según los permisos de esa sesión.

`pnpm verify` y `pnpm check:docs` son accesos equivalentes a los scripts Node.
Estos son comandos de desarrollo, no instrucciones para el usuario final.

Los scripts de escritorio, vista previa y distribución respetan `CARGO_TARGET_DIR`.
Sin esa variable usan `target` en la raíz. Si cambia la distribución del compilador,
usar un directorio de compilación distinto y conservar la misma herramienta durante
verificación y empaquetado; no mezclar objetos generados por compiladores incompatibles.
Los paquetes siguen saliendo a `target/distribution` y la vista previa a `target/preview`.

Recorrido adicional del host persistente:

```bash
cargo run --locked -p nbctl -- host-check
```

Verifica permisos y revocación contra el proceso real, sin imprimir la credencial. El
host crea un socket privado temporal en Unix y un named pipe local en Windows. Su vida
termina con el supervisor. La suite y esos consumidores pasan en la CI nativa de los tres
sistemas; eso no acredita el escritorio completo ni las comprobaciones entre cuentas de Windows.

## Rutas y responsabilidades

| Ruta | Contenido |
| --- | --- |
| `crates/nb-protocol/src/lib.rs` | Tipos públicos y máquina de estados de sesión |
| `crates/nb-protocol/src/frame.rs` | Lectura y escritura acotada de frames |
| `crates/nb-protocol/src/client.rs` | Cliente secuencial, correlación y cancelación segura |
| `crates/nb-protocol/src/capability.rs` | Claves, revisiones, instantáneas y resultados de recursos |
| `crates/nb-protocol/src/host.rs` | Credencial redactada y mensajes de autorización/control |
| `crates/nb-protocol/tests/` | Contrato de sesión y límites del transporte |
| `crates/nb-service/src/lib.rs` | Bucle de I/O y plazos |
| `crates/nb-service/src/main.rs` | Entrada stdin/stdout y salida del proceso |
| `crates/nb-service/src/auth.rs` | Emisión, hash, permisos, caducidad y revocación en memoria |
| `crates/nb-distribution` | Índice incorporado, descarga explícita, verificación y cache de paquetes |
| `crates/nb-distribution/src/installation.rs` | Registro, diario, extracción acotada y recuperación del almacén por usuario Linux |
| `apps/desktop/src-tauri/src/distribution.rs` | Trabajadores de distribución y consentimiento del escritorio, separados del host |
| `crates/nb-service/src/host.rs` | Supervisión, autenticación, permisos y sesiones comunes |
| `crates/nb-protocol/src/local/unix.rs` | Directorio/socket privado y comprobación de UID/PID |
| `crates/nb-protocol/src/local/windows.rs` | Named pipe, DACL, SID/PID, QoS y cierre acotado |
| `crates/nb-service/tests/` | Pruebas con un ejecutable hijo real |
| `crates/nb-service/tests/persistent.rs` | Misma suite de host para Unix y Windows |
| `crates/nb-service/tests/support/` | Supervisor reutilizado por las pruebas de proceso |
| `crates/nb-capability/src/lib.rs` | Contrato del propietario, escritura condicional y observación local |
| `crates/nb-capability/tests/` | Ensayo con SQLite temporal: persistencia, concurrencia y fallos |
| `crates/nbctl/` | Consumidor de desarrollo que inicia y recoge el servicio |
| `crates/nbctl/src/host_check.rs` | Recorrido real del host autorizado, sin capacidades simuladas |
| `scripts/` | Verificación con Node; pnpm usa su shim mediante cmd.exe solo en Windows |
| `scripts/shared-export.mjs` | Exportación reproducible de las dos bibliotecas compartidas |
| `scripts/verify-shared.mjs` | Verificador incluido en cada exportación, independiente del checkout |
| `.github/workflows/verify.yml` | Verificación en Linux, Windows y macOS |
| `docs/adr/` | Decisiones y alcance de cada una |
| `docs/architecture/contracts/` | Requisitos semánticos y contrato ejecutable |
| `docs/architecture/integrations/` | Adaptación y compatibilidad por aplicación |

No se crean carpetas de módulos vacíos ni APIs ficticias para aplicaciones que aún no se
integran.

`nb-capability` se ejecuta dentro del propietario, no como base de datos del hub. Sus
pruebas usan SQLite embebido y directorios temporales propios. No requieren una instalación
de SQLite ni leen bases de Sound. La compilación de esos ensayos necesita un compilador C
compatible con el target, además de Rust; es un requisito de desarrollo/CI, no de producto.

Para comprobación cruzada Windows sin linker ni compilador C Windows, comprobar las
bibliotecas `nb-capability` y `nb-service` con `--lib`; protocolo y CLI con `--all-targets`. Esa ruta
no comprueba los ensayos SQLite de Windows. La CI nativa sí debe compilar y ejecutar todo
el workspace. No configurar bibliotecas SQLite de Linux como si fueran de Windows.

## Qué comprueba la verificación

1. Enlaces locales Markdown y formato básico de la documentación.
2. Pruebas Node de exportación, integridad y procedencia frente a la fuente canónica.
3. Formato Rust.
4. Clippy con advertencias tratadas como error.
5. Pruebas del workspace, incluidas las de procesos.
6. Compilación de los ejecutables con el lockfile.

El comprobador documental no verifica enlaces web, anchors, coherencia semántica ni todas
las formas posibles de enlaces Markdown. La revisión de contratos y estado sigue siendo
necesaria. Tener un workflow no implica haberlo ejecutado en las tres plataformas.

## Recorrido con una app aislada

```bash
cargo run --locked -p nbctl -- sound-check ../NB_Sound/src-tauri/target/debug/nb-sound
cargo run --locked -p nbctl -- link-check <ejecutable> <nb.sound|nb.books|nb.selfcare>
```

`link-check` recorre lo mismo con cualquiera de las tres apps: guardado real, validación,
conflicto, autorización, respuesta perdida, cierre del enlace y reapertura. Requiere compilar la app según sus propias instrucciones y un escritorio donde pueda abrir
su ventana. Inicia y termina dos instancias con datos temporales; no lee ni modifica una
biblioteca real. `NB_SOUND_TEST_DIR` (o el de la app elegida) y los directorios XDG del hijo
quedan aislados.
No apuntar este recorrido a wrappers: el PID se valida contra el binario iniciado.

`--ui` agrega una comprobación de su ventana mediante el inspector WebKit de desarrollo
(Linux). Requiere Node, el árbol fuente de Sound en la disposición anterior, servidor Vite
en su devUrl y `WEBKIT_INSPECTOR_HTTP_SERVER=127.0.0.1:9333` en un escritorio de pruebas.
El inspector es solo de desarrollo; nunca debe habilitarse para el producto publicado.
La prueba deja abierto el ajuste diario, escribe semanal desde el cliente, comprueba la
misma página sin recarga, selecciona mensual en la ventana y espera el estado en el cliente.

## Escritorio y vista previa nativa

`apps/desktop` tiene su manifiesto pnpm y workspace Cargo propios. La base sigue siendo
verificable sin arrancar una ventana. La verificación general incluye ahora el escritorio:
formato, paletas generadas, tipos, pruebas frontend, build, fmt, Clippy y pruebas Rust.

```bash
node scripts/build-preview.mjs
./scripts/open-preview.sh
```

La vista previa integra los activos y conserva Hub, servicio y CLI vecinos. No depende
de Vite. `scripts/build-preview.mjs` elimina símbolos de depuración en Linux para reducir
su tamaño; no es un instalador con dependencias incluidas.

Para recarga durante desarrollo, compilar `nb-service` y ejecutar Tauri con
`CARGO_TARGET_DIR` apuntando al `target` de la raíz, como en README. Sin eso el binario de
servicio vecino puede faltar. El escritorio nunca intenta encontrar un servidor homónimo
en PATH ni registrar su nombre sin validar el proceso.

El [diseño](../design/desktop-interface.md) y el [registro](../architecture/contracts/registro-local.md)
describen acciones, pruebas y límites.

La apariencia comparte los roles de Material 3 documentados en
[ADR-007](../adr/ADR-007-material-you.md). Si cambia la semilla de fábrica o la biblioteca de
color, regenerar `src/palettes.css` desde el directorio del escritorio:

```bash
pnpm --dir apps/desktop palettes
pnpm --dir apps/desktop check:palettes
```

El CSS generado se excluye del formateador para conservar una salida determinista.
Los acentos personales se calculan a demanda; no deben introducir colores literales en
componentes. `scripts/material-qa.mjs` requiere una vista previa WebKitGTK con inspector
local en un entorno aislado y salida `target/material-qa`; nunca activar el inspector en
la ventana de uso normal.

## Preparación de paquetes desde el CLI

El índice está fijado en el código. No buscar `latest` ni cambiar hashes/claves para hacer
pasar una descarga que falla. El CLI no instala ni extrae los paquetes. Ejemplos para
reproducir el recorrido en Linux; `--pause-after` se evalúa por bloque recibido:

```bash
cargo build --locked -p nbctl -p nb-service
cargo run --locked -p nbctl -- packages catalog
cargo run --locked -p nbctl -- packages prepare sound-linux-x64-tar-v1.0.0 target/package-cache --pause-after 1048576
cargo run --locked -p nbctl -- packages status sound-linux-x64-tar-v1.0.0 target/package-cache
cargo run --locked -p nbctl -- packages prepare sound-linux-x64-tar-v1.0.0 target/package-cache
cargo run --locked -p nbctl -- packages verify sound-linux-x64-tar-v1.0.0 target/package-cache
cargo run --locked -p nbctl -- packages discard sound-linux-x64-tar-v1.0.0 target/package-cache
```

La pausa termina con `PACKAGE_PAUSED`; no confirma ni ejecuta un paquete. `prepare` posterior
reanuda, o reinicia si el servidor no atiende rangos. `verify` no usa red y exige contenido
listo. `discard` actúa solo sobre el hash solicitado, sin tocar apps. El directorio de cache
se crea privado; en Unix uno existente con permisos amplios se rechaza. El CLI emite estados
JSON por stdout y progreso/códigos públicos por stderr, sin rutas o URLs de red.

`scripts/build-preview.mjs` conserva también `target/preview/nbctl` para poder usar los
mismos subcomandos sin mantener resultados de compilación. No hay acceso de red al abrir
la UI por incorporar esta herramienta. Ver [contrato](../architecture/contracts/distribucion.md).

## Recorrido de instalación real

`scripts/installation-qa.mjs` requiere un Hub nativo bajo `target/qa-session`,
con `NB_HUB_QA_DIR`, `XDG_DATA_HOME` y `XDG_CONFIG_HOME` apuntando a sus directorios
aislados de ese árbol, e inspector local solo para QA. Rechaza otro entorno. Necesita
precargar un paquete auténtico firmado y compatible en el cache temporal. Instala, abre
Sound, verifica consentimiento y bloqueo por uso, retira/reinstala y consulta al propietario
para comprobar que conservó su frecuencia. Termina sin copia administrada. Puede cerrar
únicamente el Sound del almacén temporal cuyo entorno confirma ese aislamiento.
`--download` exige empezar con caché ausente y comprueba descarga pública, pausa con bytes
sin instalar y reanudación desde la ventana.

## Catálogos firmados de las apps

El verificador fija la clave editorial del propietario; no admite anclajes recibidos de
la red o proporcionados por el comando. En Linux, el CLI usa un almacén privado propio:

```bash
cargo run --locked -p nbctl -- catalogs refresh target/catalog-metadata
cargo run --locked -p nbctl -- catalogs status target/catalog-metadata
cargo run --locked -p nbctl -- packages catalog --metadata-root target/catalog-metadata
cargo run --locked -p nbctl -- installations status target/catalog-installations --metadata-root target/catalog-metadata
```

`refresh` hace la consulta de red explícita y confirma el catálogo solo si cumple firma,
frescura y monotonicidad. `status` y los listados cargan evidencia local sin consultar la
red. `catalogs verify <json> <firma>` verifica sin persistir; `catalogs accept <raíz> <json>
<firma>` acepta una prueba local bajo las mismas reglas. La opción `--metadata-root`
también sirve en preparación, verificación, instalación y retirada; sin ella el CLI usa
el índice incorporado. No borrar el almacén para sortear errores de rollback o corrupción.

El escritorio usa sus datos privados para metadatos y pide la consulta desde «Buscar
actualizaciones». `scripts/metadata-qa.mjs` requiere el mismo entorno nativo aislado e
inspector local del recorrido de instalación. La primera pasada necesita un almacén sin
catálogo remoto; `--restore` compara el estado con `target/qa-metadata/expected.json`
después de reiniciar Hub. No usar el perfil personal ni habilitar el inspector en
producto.

## Uso del cupo de CI

La verificación automática de cambios de código usa Linux. Los cambios exclusivamente
Markdown ejecutan el comprobador documental, sin reconstruir el escritorio. El workflow
Verificación admite ejecución manual con Windows/macOS; el workflow Distribución exige
explícitamente `all_platforms: true` antes de construir y firmar sus paquetes.
Esto reduce consumo habitual y no sustituye la puerta multiplataforma de una release.

## Paquetes nativos de Hub

`scripts/build-distribution.mjs` compila los sidecars con el lockfile y aplica el overlay
Tauri de distribución. Requiere el target nativo revisado y las herramientas de bundling
de Tauri para ese sistema. Rechaza directorios de salida/bundles existentes para no mezclar
candidatos. `--deb-only` permite una comprobación parcial Linux del deb y su tar derivado;
no produce una release completa ni pasa el inventario editorial de ocho formatos.

`scripts/distribution-smoke.mjs` ejecuta los consumidores desde el contenido del paquete
con su servicio vecino; en Windows instala el NSIS únicamente en el directorio de CI.
No sustituye la validación de la interfaz. El workflow Distribución usa runners nativos y
un job editorial separado; solo ese job recibe el secreto de Hub.

El verificador offline es `nbctl hub-release verify <json> <firma> <directorio>
[archivo]`. No permite elegir otra clave ni se comunica con GitHub. Las condiciones de
publicación, custodia y recuperación están en el [contrato](../architecture/contracts/distribucion-hub.md).


## Desarrollo de NB Mesh

El dominio vive en `crates/nb-mesh`. Los DTO del control están en
`crates/nb-protocol/src/mesh.rs`; `nb-service` los integra sin mezclar su identidad con la
adhesión local. `nbctl mesh node <directorio-privado>` ofrece el controlador por líneas JSON
sobre stdin/stdout para operar un nodo sin UI. `nbctl mesh status <directorio-privado>` lee
un perfil sin iniciar red; no toma control del supervisor privado de una UI en ejecución.
Los perfiles Unix requieren directorio 0700 y archivos 0600. No se pasan invitaciones o
credenciales por argumentos. Las pruebas multiproceso están en
`crates/nb-service/tests/mesh.rs`.

La clave permanece en el llavero nativo. El modo temporal es explícito para ensayos portables,
no un fallback cuando falla ese llavero. El [contrato](../architecture/contracts/mesh.md) contiene comandos,
alcance y condiciones de seguridad.

## Recursos compartidos

Crates: `nb-models` (catálogo/modelos), `nb-backup` (BIP-39/AEAD) y `nb-ports`
(estimación/colas/traits remotos desconectados). Coordinación en
`nb-service::infrastructure`; DTO v1 en `nb-protocol::infrastructure` y puertos
propietarios en `nb-capability::infrastructure`.

`nbctl infrastructure node <directorio-privado>` inicia un host propio y recibe comandos
JSON por stdin; EOF cierra ordenadamente. No admite semillas ni tokens por argumentos.
Generar/revelar frases se reserva a la UI privada; la CLI permite importar/confirmar por
stdin sin imprimirlas. Los comandos están definidos por el enum `Command` del protocolo.

Validación dirigida: `cargo test --locked -p nb-models -p nb-backup -p nb-ports` y
`cargo test --locked -p nb-service --test infrastructure`.
