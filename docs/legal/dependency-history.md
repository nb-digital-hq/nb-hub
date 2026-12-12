# Dependencias de NB Hub

> **Estado:** Implementado.

La aplicación usa paquetes instalados por sus gestores y conserva sus versiones en los
lockfiles. No incorpora código de Sound o Books. Los SVG oficiales de la suite se copian desde los originales oficiales de la marca para identificar las aplicaciones. La licencia de NB Hub
sigue siendo Apache 2.0.

| Componente | Licencia | Procedencia y uso |
| --- | --- | --- |
| Material Color Utilities, distribución nightly de KTibow | Apache-2.0 | Paquete `@ktibow/material-color-utilities-nightly`, misma versión que las apps de referencia; cálculo de paletas Material 3 |
| IBM Plex Sans Variable | OFL-1.1 | Paquete `@fontsource-variable/ibm-plex-sans` 5.3.0; fuente original, subconjunto latino sin modificar |
| Inter Variable | OFL-1.1 | Paquete `@fontsource-variable/inter`, fuente original sin modificar; Copyright 2016 The Inter Project Authors |
| Svelte | MIT | Runtime de la interfaz |
| Tauri y API JavaScript | MIT OR Apache-2.0 | Ventana nativa y puente |

Los textos íntegros de las licencias de color y tipografía se distribuyen dentro de la
vista previa, en `public/licenses`, integrados con el frontend. Inter no se vende de forma
independiente y conserva su nombre y atribución originales.

## Preparación de distribución

No se incorpora código de Sound. El índice conserva metadatos públicos de su release,
firmas y clave pública; no distribuye sus paquetes dentro de Hub.

| Componente | Licencia declarada | Uso |
| --- | --- | --- |
| reqwest 0.13.5 | MIT OR Apache-2.0 | Cliente HTTP explícito; sin TLS nativo del sistema |
| minisign-verify 0.3.0 | MIT | Verificación incremental de firmas Tauri/minisign |
| tokio-util 0.7.20 | MIT | Cancelación de operaciones de red |
| base64 0.22.1 | MIT OR Apache-2.0 | Decodificación del formato público de firmas |
| rustls 0.23.46 | Apache-2.0 OR ISC OR MIT | TLS del cliente de distribución |
| aws-lc-rs 1.19.0 | ISC AND (Apache-2.0 OR ISC) | Proveedor criptográfico de TLS |

La resolución completa y las dependencias transitivas están fijadas en `Cargo.lock`.

La gestión de instalaciones añade `tar` 0.4.46, `flate2` 1.1.11 y `semver` 1.0.28,
todos bajo MIT OR Apache-2.0, según sus manifiestos instalados. El lector tar no activa
atributos extendidos; flate2 utiliza su backend Rust. No se copia código de dominio de
Sound para extraer paquetes ni gestionar versiones.
Blake2 se utiliza para datos propios de ensayo. Ed25519-dalek 2.2 (BSD-3-Clause) también
se utiliza en la adhesión local. Keyring 4.2.0 (MIT OR Apache-2.0)
custodia la identidad en `nb-identity`. Los metadatos de licencia se comprobaron en los manifiestos de los
paquetes instalados.

## Textos incluidos en los paquetes

El overlay de distribución incorpora `THIRD_PARTY_NOTICES.txt`, generado desde los
metadatos y archivos de licencia de las dependencias fijadas por ambos lockfiles Rust y
los cuatro paquetes de interfaz utilizados. Conserva textos íntegros, atribuciones y
enlaces a sus fuentes; puede incluir dependencias de compilación además de las de ejecución.

Algunos paquetes publicados no incluyen su texto de licencia. Sus referencias revisadas
están fijadas por versión, procedencia y SHA-256 en `distribution/license-overrides.json`.
Los textos de alloc-stdlib, dlopen2/derive y tauri-plugin se obtuvieron de sus commits
upstream declarados en `.cargo_vcs_info.json`. libappindicator-sys comparte el commit de
libappindicator 0.9.0 y conserva su texto MIT. Para selectors se incluye el texto normativo
MPL-2.0, conservado también por cssparser, y el enlace al código fuente de su versión.
No se incorporó código de Sound ni Books para generar estos avisos.

Un paquete sin declaración o sin texto revisado detiene la generación. No se completa
automáticamente una licencia desconocida a partir de su nombre. El consumidor empaquetado
comprueba que los avisos acompañen a la licencia del proyecto antes de cerrar su recorrido.

## Autoactualización de Hub

`tauri-plugin-updater` 2.14.1, bajo MIT OR Apache-2.0, ejecuta la instalación nativa
de paquetes firmados del propio Hub. Evita reimplementar instaladores y sustitución
de aplicaciones por plataforma. `reqwest` 0.13.5 se reutiliza en el escritorio para
aplicar límites de respuesta, HTTPS y destinos permitidos antes de entregar bytes al
verificador. Las versiones resueltas están fijadas en el lockfile del escritorio.

`tauri-plugin-single-instance` 2.5.5 (MIT OR Apache-2.0, Rust mínimo 1.90) impide
instancias normales duplicadas de Hub y solicita foco a la ventana existente.
Se registra antes de los demás plugins. No se registran argumentos ni directorios
recibidos de una segunda apertura.

## Descubrimiento de aplicaciones

`notify` 8.2.1 (CC0-1.0) recibe notificaciones nativas de directorios, sin vigilancia
recursiva del disco. `winreg` 0.56.0 (MIT) lee ubicaciones públicas de instalación
exclusivamente en Windows. Las declaraciones se comprobaron en los manifiestos
resueltos; sus dependencias están fijadas en el lockfile del escritorio y se
incorporan al generador de avisos por plataforma.


## Bandeja y comprobación de panel

Tauri 2.12.5 habilita su característica `tray-icon` (MIT/Apache-2.0), con
`tray-icon` 0.25.1 (MIT OR Apache-2.0), menú e integración nativa por plataforma.
En Linux, `dbus` 0.9.12 (Apache-2.0/MIT) comprueba el panel StatusNotifier existente;
no crea un bus ni expone secretos. Licencias verificadas en los manifiestos descargados.
Los avisos generados del paquete conservan las licencias de las dependencias transitivas.

`webkit2gtk` 2.0.2 (MIT), ya transitiva en Tauri Linux, se declara directamente para
terminar mediante su API pública el proceso de contenido del único webview al cerrar.
Se mantiene la versión del lockfile y la compatibilidad mínima de WebKitGTK de Tauri.


## NB Mesh

Dependencias directas nuevas verificadas en sus manifiestos descargados:

| Biblioteca | Versión | Licencia | Uso |
| --- | --- | --- | --- |
| rustls | 0.23.46 | Apache-2.0 OR ISC OR MIT | TLS 1.3, firma de handshake y pin de clave pública |
| tokio-rustls | 0.26.6 | MIT OR Apache-2.0 | Transporte asíncrono |
| rcgen | 0.14.10 | MIT OR Apache-2.0 | Claves/certificados locales Ed25519 |
| x509-parser | 0.18.1 | MIT OR Apache-2.0 | Validación estructural y extracción de la clave Ed25519 |
| mdns-sd | 0.22.0 | Apache-2.0 OR MIT | Descubrimiento local no confiable |
| if-addrs | 0.15.0 | MIT OR BSD-3-Clause | Interfaces reales del equipo |
| qrcode | 0.15.0 | MIT OR Apache-2.0 | Encoder QR, SVG generado por la aplicación |

La custodia usa `keyring` 4.2.0, ya presente, con un namespace distinto de la adhesión local.
Los avisos generados conservan las licencias transitivas. La utilidad de directorio anclado
reutiliza código propio Apache-2.0 de este repositorio, sin copiar código de apps propietarias.

`asn1-rs-impl` 0.2.0 declara MIT/Apache-2.0 pero su paquete omite los textos.
Se incluye la alternativa MIT del commit publicado
`a20e5f7319c896737ad0f2557037817b91ad854f` de `rusticata/asn1-rs`.
`distribution/license-overrides.json` fija la URL y SHA-256 del texto original;
el generador comprueba esa huella antes de incluirlo.

## Modelos, respaldos y puertos

Dependencias directas nuevas verificadas en sus manifiestos:

| Biblioteca | Versión | Licencia | Uso |
| --- | --- | --- | --- |
| bip39 | 2.2.2 | CC0-1.0 | Frase estándar, checksum y seed BIP-39 |
| chacha20poly1305 | 0.10.1 | Apache-2.0 OR MIT | AEAD XChaCha20-Poly1305 por bloques |
| hkdf | 0.12.4 | MIT OR Apache-2.0 | Separación de clave por contenedor |
| fs2 | 0.4.3 | MIT/Apache-2.0 | Espacio disponible en el volumen de modelos |

Se reutilizan SHA-256, minisign, Ed25519 y el llavero ya presentes. No se incorpora código
de las apps propietarias ni modelos sin licencia. `bitcoin_hashes` 0.14.101 declara
CC0-1.0 y omite su texto en el paquete; se incluye el texto CC0-1.0 del repositorio oficial
SPDX, fijado a commit y SHA-256 en `distribution/license-overrides.json`.


## Licencias multiplataforma

Se revisaron los metadatos bloqueados de ambos manifiestos para
`x86_64-pc-windows-msvc`, `aarch64-apple-darwin` y `x86_64-unknown-linux-gnu`:
531 paquetes externos únicos; 24 requieren textos externos revisados.
Los tres paquetes webview2-com/com-sys/com-macros conservan el texto MIT de
los commits upstream publicados en sus archivos `.cargo_vcs_info.json`.

Trece paquetes de la familia objc2, block2 y dispatch2 omiten textos en sus archivos
crate. Sus commits originales enlazan MIT desde `LICENSE.md`, pero ese archivo solo
explica las alternativas y los límites de los SDK de Apple: no contiene el texto MIT.
Se incluye la alternativa MIT íntegra y su atribución desde el commit upstream
`ee9a7ada2131f5944b8750428e265c15632f2a19`, que corrige expresamente esa omisión
(issue 826 de objc2). No se transforma una explicación de licencia en un texto íntegro.
Cada versión queda fijada en el índice de overrides con URL y SHA-256.
La generación completa de avisos se verificó para los tres triples, sin compilar ni
atribuir validación nativa de Windows o macOS al equipo Linux.
