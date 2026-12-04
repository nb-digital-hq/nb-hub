# Inventario y descubrimiento de aplicaciones

> **Estado:** Aplicable.

Alcance: escritorio de NB Hub; no modifica el protocolo de dominio.
Implementación: `apps/desktop/src-tauri/src/discovery.rs` y puente `runtime.rs`.

## Autoridad y estados

El catálogo de presentación tiene siete fichas: Sound, Books, SelfCare, Hub,
Capital, Vault y Memory. El inventario de binarios solo admite las tres apps con contrato
de escritorio conocido. Hub informa su propio estado y versión desde Tauri.
Las otras tres fichas permanecen próximas hasta incorporar un binario y su contrato real.
Un nombre o SVG no habilita instalación ni capacidades.

Se separan presencia física, selección del Hub y autorización de dominio:

- **Detectada sin vincular:** ejecutable accesible en una ubicación pública conocida; no
  seleccionado en el registro propio de Hub.
- **Vinculada:** el usuario eligió esa instalación, automáticamente desde el inventario o
  mediante el selector de archivos. Esto permite abrirla; no concede acceso a sus datos.
- **Instalada por Hub:** registro administrado propio presente. Abrir sigue verificando
  el paquete y el árbol mediante el gestor existente.
- **Selección no disponible:** la copia elegida desapareció. No se sustituye silenciosamente
  por otra. El usuario puede adoptar otra detectada o elegir una ruta.
- **Instalable:** oferta autenticada y compatible del gestor existente, sin instalación elegida.
- **Sin instalación compatible:** no se encontró binario ni oferta compatible. La consulta
  de disponibilidad es explícita; no implica que la aplicación no exista en otras plataformas.
- **Próxima:** no hay contrato distribuible incorporado para ese pilar.

`installed` describe presencia, `linked` selección y `detected` descubrimiento público.
`source`, `candidateCount` y `selectionMissing` completan el estado; no viajan rutas al webview.
La versión propia procede de Tauri; una versión administrada procede de su registro verificado.
No se ejecuta un binario para adivinar su versión.

## Fuentes por plataforma

| Plataforma | Fuentes implementadas | Límites |
| --- | --- | --- |
| Linux | `/usr/bin`, `/usr/local/bin`, bin de usuario; ubicaciones conocidas en `/opt`, `~/.local/opt` y `~/Applications`; `.desktop` XDG; AppImage con nombre NB conocido | Sin búsqueda recursiva, sin ejecutar `Exec`, sin wrappers de shell |
| macOS | Bundles conocidos de las tres apps en `/Applications` y `~/Applications` | Nombres de bundle/ejecutable declarados; no se inspeccionan documentos ni bibliotecas privadas |
| Windows | Carpetas conocidas bajo Program Files y LocalAppData; App Paths y Uninstall de HKCU/HKLM, vistas de 32 y 64 bits | Se leen ubicación/nombre/icono; nunca se ejecuta `UninstallString` ni se consulta configuración privada |

La búsqueda de `.desktop` admite ejecutable directo, con comillas para espacios y códigos
estándar de archivos omitidos al abrir sin argumentos. Rechaza `sh -c`, `env`, variables,
argumentos estáticos, códigos desconocidos, duplicados ambiguos, entradas ocultas y terminales.
Las entradas deben identificar una app conocida y un nombre de ejecutable compatible.
No se siguen enlaces simbólicos del archivo `.desktop`; los ejecutables sí se canonicalizan
para deduplicar accesos públicos a la misma copia.

No se inventan IDs Flatpak: la suite no se distribuye como Flatpak.
Entradas con `flatpak run` u otros wrappers no compatibles se omiten. El selector manual
continúa como respaldo para ejecutables directos y AppImage.

## Límites y vigilancia

- Máximo 2048 entradas por directorio o rama de registro revisada.
- Máximo 64 KiB por `.desktop`; nombres/ubicaciones se filtran antes de leer contenido.
- Máximo 16 raíces adicionales de `XDG_DATA_DIRS`.
- Directorios vigilados sin recursión; se añaden los padres pertinentes y los registros
  propios de instalaciones administradas y padres de ejecutables seleccionados. No se vigilan datos de dominio ni todo el disco.
- Un trabajador fuera del webview mantiene la instantánea. Los eventos nativos se agrupan
  mediante una bandera; no se acumula una cola de eventos sin límite.
- Máximo una revisión cada 750 ms durante una ráfaga y reconciliación cada 60 segundos para
  eventos perdidos, directorios nuevos y cambios exclusivamente en el registro Windows.
- Si no se puede vigilar todo, el estado ofrece comprobación periódica. El indicador de
  detección activa requiere también que el frontend tenga su suscripción disponible.
- El sondeo de salud existente baja de 4 a 15 segundos. Los cambios de inventario llegan
  mediante `applications-changed`, sin esperar ese sondeo.

No se consulta la red durante el descubrimiento. Las descargas siguen requiriendo una
acción explícita del usuario y el contrato de [instalaciones](instalaciones.md).

## Adopción y apertura

`use_detected_app(id, revision)` exige una app soportada, una instantánea vigente y un
candidato todavía ejecutable. Guarda la elección en `applications.json`, mediante el
reemplazo atómico existente, sin abrir la app ni conceder permisos de capacidades.
Una revisión antigua se rechaza; el consumidor vuelve a consultar.

`choose_app` conserva el selector nativo y la validación de ejecutable. La prioridad de
apertura es selección explícita, copia administrada y candidato conocido, manteniendo
el rechazo de una selección perdida. Una ruta de descubrimiento no es evidencia editorial
ni una autorización para el host. Sound conserva prueba de identidad y consentimiento.

`rescan_applications` solicita una revisión agrupada. La revisión de selección cambia
solo al cambiar los candidatos. Los eventos de recibos o selección pueden invalidar la UI
sin cambiar esa revisión, evitando rechazos por actividad de disco ajena al candidato.
Una revisión obsoleta produce `INVENTORY_CHANGED` sin escritura.
La notificación contiene únicamente la revisión del inventario; no expone rutas, nombres de usuario ni credenciales.
El frontend vuelve a leer el estado confirmado por Rust.

## Verificación

Las pruebas portables ejercitan planes de los tres SO y parser/rechazos. Las pruebas de
archivos Linux comprueban permisos, deduplicación, cambios y límites. La prueba visual usa
binarios reales y metadatos públicos aislados; no registra proveedores ni capacidades de ensayo.

