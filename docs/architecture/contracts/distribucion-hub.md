# Distribución de NB Hub

> **Estado:** Aplicable.

Decisión: [ADR-012](../../adr/ADR-012-distribucion-hub.md).

## Paquetes y proceso

La configuración base sigue siendo de desarrollo. `tauri.distribution.conf.json` activa
paquetes con frontend integrado, licencias y los binarios `nb-service` y `nbctl` vecinos
de `nb-hub`. Los sidecars llevan el sufijo del target al preparar Tauri; el paquete
los instala sin ese sufijo. Solo se compila nativamente para los tres targets revisados.

| Plataforma | Target | Formatos previstos |
| --- | --- | --- |
| Linux | x86_64-unknown-linux-gnu | deb, rpm, AppImage y tar.gz |
| Windows | x86_64-pc-windows-msvc | NSIS por usuario y MSI |
| macOS | aarch64-apple-darwin | app.tar.gz y DMG |

`build-distribution.mjs` rechaza carpetas de salida/bundles existentes para no mezclar
candidatos. El tar Linux deriva del deb generado, no de una instalación personal.
`--deb-only` permite validar ese recorrido localmente; produce un inventario incompleto
que el firmador no acepta como una release. No habilita otros formatos por inferencia.
Cada paquete conserva sus requisitos del sistema. El instalador Windows incluye WebView2
offline; no crea un servicio privilegiado. El servicio del hub sigue supervisado por sesión.

`distribution-smoke.mjs` comprueba los tres ejecutables dentro del deb extraído, la app
macOS o la instalación NSIS de CI. Ejecuta `ping`, `capabilities` y `host-check` usando
su propio servicio vecino. No llama datos de Sound ni acredita la interfaz completa.

## Firma y verificación

Se autorizó el 2026-11-29 unificar la firma editorial con la llave local de la suite.
El secreto de destino conserva el nombre `HUB_SIGNING_PRIVATE_KEY`; el anclaje público
está en `distribution/hub.pub`. Su huella SHA-256 Ed25519 vigente es
`0f24d3575448d3a28f2c177892fd6c745269439eb5a15bbf7ddbb42800782803`.
La llave privada se custodia fuera del repositorio y en el secreto `HUB_SIGNING_PRIVATE_KEY`
de GitHub Actions. Es la llave editorial común de la suite: producto, repositorio y metadatos
firmados delimitan cada artefacto. Hay un solo anclaje vigente; no se aceptan firmas antiguas.

Cada paquete tiene firma Tauri/minisign separada, ligada a su versión mediante el
comentario autenticado. `hub-release.json` incluye esquema 1, producto `nb.hub`,
repositorio fijo, versión estable, tag, commit de 40 caracteres hexadecimales y los ocho
formatos conocidos con nombre, plataforma, arquitectura, tamaño, SHA-256 y firma.
El inventario también se firma. No contiene claves proporcionadas por la descarga.

`nbctl hub-release verify <inventario> <firma> <directorio> [archivo]` verifica
offline contra el anclaje compilado. Autentica los bytes antes de parsearlos; rechaza
campos desconocidos, rutas, inventarios incompletos, productos/repositorios ajenos,
versiones/nombres incoherentes, firmas ajenas y archivos alterados. Límites: 64 KiB para
el inventario, 4096 bytes por firma y 1 GiB por paquete. Hash y firma del paquete se
verifican incrementalmente sobre el descriptor leído. La operación no extrae ni ejecuta.
Deserializar el tipo no permite usarlo como evidencia verificada.

El inventario es una prueba histórica de release, sin oferta dinámica ni caducidad.
No afirma que una versión sea la más reciente. El nuevo [contrato de actualización propia](autoactualizacion-hub.md) usa firmas ligadas a versión y un catálogo separado.
La firma editorial no sustituye la firma de código del sistema operativo.

## CI, publicación y límites

El workflow Distribución ejecuta primero la verificación reutilizable de los tres
sistemas, después construye y prueba los paquetes nativos. Solo entonces el job editorial
recibe la clave, firma, verifica todo con el anclaje y crea un borrador de release.
Sin `sign` ni tag, un lanzamiento manual conserva únicamente artefactos de CI.

El editor comprueba la audiencia del repositorio, que el tag apunte al commit firmado
y que no exista ya una release con esa versión. No reemplaza una release ni sobrescribe
sus activos. Un fallo de subida conserva el borrador, sin convertirlo en publicado;
su recuperación requiere revisar el mismo candidato. El borrador se publica después de
descargar/verificar su inventario y sus paquetes y ejecutar el recorrido nativo disponible.

El repositorio y sus releases son públicos. No hay Authenticode comercial, Developer ID ni
notarización: los paquetes de Windows y macOS se publican sin firma del sistema operativo.
La compilación, el consumidor empaquetado, la instalación y la interfaz son comprobaciones
distintas.

