# ADR-001: arranque privado del servicio y contrato local inicial

> **Estado:** Aceptado.
> Alcance y evidencia: se conservan las notas de implementación y plataforma del acta.

Estado: aceptado. Define la sesión privada; el canal entre aplicaciones independientes es el
de [ADR-002](ADR-002-host-local-autorizado.md).
Fecha: 2026-11-11.

## Contexto

La primera base ejecutable debe validar límites de mensajes, negociación y ciclo de vida
en procesos reales sin tocar Sound ni publicar un canal privilegiado sin autorización.
El proyecto debe mantener Rust para servicios y Tauri 2 + Svelte 5 para la interfaz futura,
con Linux, Windows y macOS como plataformas de escritorio objetivo.

## Decisión

El primer transporte usa stdin/stdout privados entre un padre y un proceso hijo. No usa
terminal compartida, shell, archivos de credenciales, puertos TCP ni nombres globales.
`nbctl` localiza `nb-service` junto a su propio ejecutable y lo inicia directamente.
stderr queda reservado para códigos operativos; stdout contiene exclusivamente frames.

Este canal concede acceso solo al extremo que posee la tubería del proceso. No demuestra
que el padre sea el Hub oficial y no se utiliza para autorizar acceso a datos de apps.
Esta sesión solo negocia versión, consulta salud, obtiene un catálogo vacío y cierra
el hijo. No existen operaciones de dominio, registro de proveedores ni acceso a Sound.

Cada ejecución de `nbctl` crea una sesión privada. El host persistente y las apps
independientes tienen su propia frontera de autenticación y autorización, definida en
ADR-002 y ADR-003.

Se emplea un workspace Cargo con tres crates:

- `nb-protocol`: tipos del contrato, framing, estado de sesión y cliente.
- `nb-service`: bucle de servicio y ejecutable privado.
- `nbctl`: consumidor de desarrollo, sin interfaz de producto.

Dependencias directas: Serde y serde_json para JSON tipado; thiserror para errores
estructurados; Tokio para I/O, plazos y subprocesos. Sus versiones resueltas se fijan en
`Cargo.lock`. No se porta código de Sound ni se incorpora lógica de sus respaldos.
Los paquetes son privados y no se publican en un registro.
El código nuevo se licencia Apache 2.0 conforme al manifiesto; las aplicaciones existentes
conservan su licencia. Comunicar procesos no autoriza copiar o enlazar código GPL dentro
de este proyecto sin revisar previamente sus obligaciones.

## Framing y ciclo de vida

Cada mensaje: longitud de 4 bytes big-endian, seguida de JSON UTF-8 de 1 a 65.536 bytes.
La longitud se valida antes de reservar el cuerpo. La salida se serializa con un límite
de memoria antes de escribir su cabecera. El protocolo completo está en
[IPC local v1](../architecture/contracts/ipc-v1.md).

Plazos iniciales: 5 s para leer el primer mensaje; 60 s por mensaje posterior, incluyendo
inactividad; 5 s para escribir cada respuesta. Son límites del canal de desarrollo,
no una política futura de disponibilidad de apps. `nbctl` limita el recorrido a 10 s.

EOF entre frames termina normalmente; cabecera/cuerpo incompleto, JSON inválido o longitud
inválida terminan con fallo. Los errores de sesión respondidos cierran el canal después
de enviar el código. No se refleja el contenido recibido en registros.

Tokio documenta que su stdin usa una lectura bloqueante que no puede cancelarse. Por eso
el ejecutable llama a `shutdown_background` al terminar el bucle: el proceso puede salir
al vencer su plazo incluso si el padre conserva abierto el escritor. Una prueba de proceso
cubre esta condición. Referencia: documentación del módulo `tokio::io::stdin` de la versión
resuelta, disponible en `cargo doc`.

## Seguridad y límites

El adversario contemplado es un extremo que envía mensajes malformados, incompatibles,
repetidos, grandes o incompletos, o deja de leer/responder. Se limitan asignaciones por
mensaje, tiempo, datos registrados y número de solicitudes en vuelo del cliente.

Se confía en el ejecutable vecino y en la integridad de su directorio. Este arranque no
protege frente a un ejecutable sustituido, malware con acceso al proceso, administrador,
depurador del mismo usuario ni un padre que delegue sus descriptores a terceros.
El instalador futuro deberá asegurar procedencia e integridad de los binarios.

## Alternativas y evolución

TCP local añade un puerto y no identifica por sí solo al llamador. Los sockets Unix y
named pipes son candidatos para el host persistente; necesitarán permisos y credenciales
por plataforma, provisionamiento de confianza y revocación. No se elige una biblioteca
para esos transportes antes de probar su frontera de seguridad.

Las tuberías resuelven la sesión privada sin prometer conexión entre apps; el acceso
persistente lo resuelve ADR-002.
