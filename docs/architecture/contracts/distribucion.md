# Preparación de paquetes de distribución

> **Estado:** Aplicable.

Implementado en `nb-distribution` y `nbctl packages`. En Linux, los paquetes compatibles de
NB Sound, NB Books y NB SelfCare se instalan por usuario desde la interfaz; los demás formatos
se preparan y verifican, y los instala el sistema operativo.

## Alcance y confianza

La preparación descarga contenidos sin extraerlos, ejecutarlos ni registrarlos como instalaciones.
No sustituye un ejecutable del usuario, abre bases de apps ni les impone otro actualizador.
La red pertenece a este consumidor explícito, separada del host IPC local.

La instalación es una operación independiente sobre otro almacén, descrita en el
[contrato de instalaciones](instalaciones.md). No se concede esa capacidad por preparar
un paquete ni se atribuye el contrato administrado a un artefacto que no lo implemente.

El índice `crates/nb-distribution/catalog.json` se incorpora al binario. Fija por revisión
aplicación, repositorio, versión, tag, nombre, plataforma, arquitectura, formato, tamaño,
SHA-256, firma Tauri/minisign y clave pública. Su confianza inicial procede del código/binario
de Hub aceptado por el usuario. En Linux se compone con el
[catálogo firmado de Sound](catalogo-remoto.md), consultado explícitamente y persistido
con protección contra rollback. No se usa `latest.json` como autoridad de estos metadatos.
La firma y distribución del propio NB Hub se describen en su [contrato](distribucion-hub.md).

Cada artefacto debe satisfacer tamaño exacto, SHA-256 fijado y firma Ed25519 prehash, incluido
el comentario autenticado de minisign. El hash vincula los bytes exactos a los metadatos
revisados; la firma identifica su clave editorial. Un manifiesto remoto de Tauri, por sí
solo, no aporta esa vinculación de todos los campos. No se hereda confianza por el nombre
`NB`, por elegir un ejecutable o por una firma con una clave proporcionada por la descarga.
Los campos del artefacto son inmutables fuera de la biblioteca. Deserializar metadatos
no les otorga confianza: la carga del índice incorporado o la verificación del catálogo
firmado habilitan su uso; ese estado no se serializa ni se acepta del JSON. El CLI solo
acepta IDs de esas fuentes; `--metadata-root` selecciona explícitamente el almacén remoto.

## Estados y operaciones

| Estado | Significado |
| --- | --- |
| `absent` | No hay contenido parcial ni publicado |
| `partial` | Bytes sin verificar; pueden proceder de una pausa o caída, incluso tener ya el tamaño final |
| `ready` | Se acaba de verificar íntegramente el contenido publicado |
| `corrupt` | Contenido publicado inválido, o parcial mayor que el tamaño fijado |

`prepare` obtiene bloqueo exclusivo por hash. Un paquete publicado se verifica sin usar la
red. Un parcial completo se verifica y publica sin volver a descargar. Otro parcial solicita
`Range: bytes=N-`: una respuesta 206 debe indicar exactamente N, el final y el total esperados;
si el servidor responde 200 válido, se reinicia desde cero. No se concatenan dos archivos.
Estados HTTP, codificación o rangos inválidos se rechazan antes de truncar el parcial.
Un corte conserva los bytes recibidos para un intento posterior; no se reintenta en bucle.

Un token de cancelación interrumpe la espera de red y sincroniza el parcial. El CLI conecta
Ctrl+C con ese token y ofrece `--pause-after` para pausas reproducibles por presupuesto de
bytes. El umbral se evalúa por bloque, no es un tamaño exacto del archivo resultante.
La verificación local y el commit no se interrumpen a mitad. Disco y criptografía usan lectura
incremental; al incorporarlos a la UI deben ejecutarse en un trabajador, no en su hilo.

`status` verifica de nuevo los contenidos publicados; `verify` solo tiene éxito en `ready`.
`discard` elimina exclusivamente `.part`/`.package` del hash solicitado, bajo el mismo bloqueo.
No elimina instalaciones ni datos. Los archivos de bloqueo se conservan para evitar que
otro proceso abra un bloqueo distinto mientras el anterior sigue vivo.

## Red y almacenamiento

Solo HTTPS, sin autenticación ni cabeceras privadas, con identidad de contenido sin compresión.
Destinos: `github.com`, `release-assets.githubusercontent.com`, `objects.githubusercontent.com`,
puerto 443 y hasta cinco redirecciones. Sin URLs arbitrarias recibidas del usuario/servidor.
Timeouts: conexión 10 s, lectura 30 s, solicitud 15 minutos. El cuerpo nunca puede superar el
tamaño fijado, aunque no tenga `Content-Length`.

En Unix el directorio debe pertenecer al usuario y ser privado; archivos regulares con modo
600 y un solo enlace. Las operaciones relativas se anclan a su descriptor abierto con
`NOFOLLOW`; una sustitución de la ruta no redirige las escrituras. El bloqueo usa el SO y se
libera al cerrar/morir el proceso. Solo se publica con rename después de sincronizar y
verificar; se sincroniza el directorio. Tras una caída se consulta el estado y se reconcilia.
El progreso al 100 % no equivale a `ready`: debe completarse la verificación.
No se conserva una marca local como prueba suficiente de autenticidad. No se habilita el
bit ejecutable. No se pretende aislar procesos maliciosos del mismo usuario.

Windows tiene implementación portable de archivos/bloqueo, todavía experimental: su suite
de preparación pasó en CI nativa, pero faltan comprobaciones específicas de DACL y reparse
points. macOS también pasó la suite nativa; el recorrido de escritorio conserva sus límites. La aceptación de bytes de un formato no implica poder instalarlo en esa plataforma.

## Entrada de nuevas versiones y aplicaciones

Revisar publicación, firma y clave por un canal de confianza; incorporar metadatos exactos
al índice y comprobar descarga real. No sustituir la clave a partir de una respuesta de red.
La actualización dinámica de Sound usa el catálogo autenticado con caducidad y protección
contra rollback; la rotación requiere distribuir un nuevo anclaje revisado de Hub.
Los datos/migraciones siguen en cada app;
un rollback de binarios no implica poder revertir su base.


## Presentación por aplicación

El puente de escritorio mantiene una sola exclusión de operaciones, pero identifica cada
trabajo con `targetApp`. `distribution_status` devuelve `busy` para la exclusión global y
`job` únicamente en la consulta de su app. Durante esa exclusión no vuelve a leer el almacén;
la UI conserva la última instantánea de metadatos de cada app y no sustituye una oferta por
los campos omitidos del progreso. La reapertura recupera el destinatario desde Rust.
La pausa admite `targetApp` y no cancela un trabajo que pertenezca a otra app.

El consumidor consulta las tres apps de forma independiente; un error en una no impide
actualizar las otras. Un error de lectura invalida el trabajo anterior de esa app para no
retener un bloqueo visual después de terminar. Los errores operativos permanecen en su
ficha hasta resolverlos, descartarlos o iniciar otra acción. Descarga, verificación,
preparación pendiente, descarte, instalación y actualización se muestran dentro de su
propia tarjeta en todas las densidades. Los avisos transitorios usan el toast global.
No se cambia la verificación editorial ni se amplía la oferta histórica de Sound retirada.
