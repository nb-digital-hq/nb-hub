# Modelos IA compartidos — contrato v1

> **Estado:** Aplicable.

Implementado en local en `nb-models`, el servicio, el IPC del consumidor y el escritorio.
No se incorpora un modelo oficial ni una descarga pública sin catálogo firmado y licencia.

## Autoridad y confianza

El supervisor configura una única raíz de modelos dentro de los datos del Hub por
usuario. El host es el único escritor por IPC. Las apps reciben referencias verificadas,
no comandos de descarga, retirada ni escritura arbitraria. La separación de permisos IPC
no es un sandbox contra otros procesos maliciosos del mismo usuario del sistema operativo.

El primer catálogo requiere consentimiento a su clave editorial completa Ed25519 (base64,
32 bytes), comparada con una fuente de confianza. Esa clave queda fijada para este almacén;
una clave distinta se rechaza. No se descarga un catálogo durante el arranque.
El archivo de importación contiene `body` (JSON UTF-8 exacto), `signature` (firma Ed25519
base64 de esos bytes) y `publisher` (clave editorial). No se confía en una clave simplemente
porque venga dentro del archivo: la UI exige aceptación explícita del usuario.

El cuerpo contiene `schema: 1`, `revision` positiva y `models` (hasta 32). Cada modelo:
`id`, `version` semver, `name`, `runtime`, `bytes`, `sha256`, `url`, `signature`,
`public_key`, `required_by` y `license`. La firma y clave de **cada artefacto** siguen
el formato minisign prehash, base64 del texto original, incluido su comentario firmado.
La firma editorial del catálogo autentica también esas claves y todos los metadatos.

Se rechazan rollback, revisión igual con otro contenido e IDs reutilizados con distintos
bytes, hash, versión, clave o firma. El catálogo conserva sus IDs históricos; retirar
bytes del almacén no elimina esa evidencia. Para publicar otros bytes se necesita otro ID.
`ApplicationModelRequirements` congela la declaración propia de una app: `schema:1`,
`app` y lista `models` de `model_id`, `version` exacta y `runtime`. El adaptador la
distribuye y solicita autorización para esos IDs; no se escanean configuraciones privadas.
Hoy no se registra ninguna declaración supuesta de las apps intactas.

`required_by` solo admite IDs de las seis apps pilares y Hub; es una declaración de
requisitos, no confirma que exista un adaptador ni que esa app esté disponible.

## Almacén y descargas

Se reutiliza el cache y verificador de `nb-distribution`, no su registro de aplicaciones.
Un artefacto de modelo no es instalable como ejecutable. Los bytes se identifican por
SHA-256 y se comparten en una sola ruta por usuario. No se extraen ni ejecutan archivos.

HTTPS sin credenciales ni redirecciones; compresión HTTP deshabilitada. HTTP literal
`127.0.0.1`/`[::1]` exige consentimiento separado y compilación de desarrollo; una release
no lo acepta. Los ensayos locales nunca se registran como modelos oficiales.
Se verifica tamaño exacto (1 byte–64 GiB), SHA-256 y firmas minisign antes de publicar.
La reanudación exige `Content-Range` exacto; una respuesta completa válida puede reiniciar
el parcial. Pausa conserva los bytes descargados. El parcial nunca se entrega como modelo.
Solo hay una descarga simultánea; el espacio disponible se comprueba antes de iniciarla,
con margen de 16 MiB. ENOSPC u otro error no confirma disponibilidad.

Los archivos y locks privados conservan las verificaciones Unix de propietario, modo,
enlaces simbólicos y enlaces duros de `nb-distribution`. El catálogo se persiste con
staging y reemplazo. La UI muestra progreso y errores dentro de la fila correspondiente.
La lista no hashea archivos: tras reiniciar o cambiar tamaño/fecha, muestra pendiente
de verificar. La verificación explícita se ejecuta en un worker cancelable. Resolver
una referencia vuelve a verificar íntegramente los bytes fuera del bucle de red. El host cancela descargas al salir.

## IPC consumidor v1

`Operation::ResolveModel { model_id }` requiere `Permission::ResolveModel { model_id }`
concedido por el supervisor al principal concreto. Responde `ModelReference` con `model_id`,
`path` canónico, `bytes`, `sha256` y `lease_seconds: 60`, o `InfrastructureUnavailable`. La consulta no
permite cambiar el almacén. La app abre el archivo inmediatamente, conserva el descriptor
y renueva antes de vencer el lease si sigue usando el modelo. La retirada es rechazada
mientras exista un lease vigente o descarga activa. Las apps no escriben el archivo.

Los estados de UI son `absent`, `downloading`, `paused`, `unverified`, `verifying`,
`ready` y `corrupt`.
Disponibilidad significa bytes verificados; no certifica compatibilidad semántica del
runtime. La app propietaria valida su formato, arquitectura y versión antes de consumirlo.

## Autonomía y fallback

Si Hub no está instalado, no responde, no ofrece este contrato o falta autorización,
la app conserva su gestor local y sus funciones offline. No intenta abrir rutas privadas
ni crear el almacén de NB Hub. Una app que consuma modelos compartidos declara los IDs y
versiones que realmente usa. Ningún modelo descargado por separado se migra o borra silenciosamente.

Véase el [ADR-016](../../adr/ADR-016-recursos-locales-y-puertos.md).
