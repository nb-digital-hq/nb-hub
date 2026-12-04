# IPC local v1: sesión privada

> **Estado:** Aplicable.

Implementado en `nb-protocol`, `nb-service` y `nbctl`. Es un contrato interno, no una API pública.

## Alcance

La sesión privada solo ofrece salud y descubrimiento. Las operaciones de dominio, suscripciones
y revisiones viajan por el [host local](host-local.md) y el [registro](registro-local.md), según
la [interacción bidireccional](interaccion.md).
El [ADR-001](../../adr/ADR-001-arranque-local.md) define transporte, confianza y límites.
El [host local](host-local.md) añade autenticación previa por socket y permisos. El modo
privado por stdin/stdout mantiene sus mensajes; no requiere la autenticación de socket.

## Mensajes

Prefijo binario de longitud de 4 bytes big-endian y JSON UTF-8 sin separadores. El tamaño
máximo del JSON serializado es 65.536 bytes; tamaño cero se rechaza.

Solicitud de negociación, antes de cualquier otra operación:

```json
{"id":1,"method":"hello","params":{"protocol_version":1}}
```

Respuesta:

```json
{"id":1,"status":"ok","data":{"type":"hello","protocol_version":1}}
```

El identificador es entero entre 1 y 9.007.199.254.740.991, estrictamente creciente en la
sesión. No es una revisión de datos ni una clave durable de deduplicación. Se puede
reiniciar la secuencia en una conexión nueva. El cliente mantiene una solicitud en vuelo.

| Método | Parámetros | `data` de éxito |
| --- | --- | --- |
| `hello` | `protocol_version`: entero u16 | `type: hello`, `protocol_version: 1` |
| `ping` | Sin parámetros | `type: pong` |
| `list_capabilities` | Sin parámetros | `type: capabilities`, `capabilities: []` |
| `shutdown` | Sin parámetros | `type: shutting_down` |

Los valores de las celdas describen campos JSON; los ejemplos siguientes son mensajes reales:

```json
{"id":2,"method":"ping"}
```

```json
{"id":2,"status":"ok","data":{"type":"pong"}}
```

```json
{"id":3,"method":"list_capabilities"}
```

```json
{"id":3,"status":"ok","data":{"type":"capabilities","capabilities":[]}}
```

Una versión de transporte incompatible se responde y cierra:

```json
{"id":1,"status":"error","data":"INCOMPATIBLE_VERSION"}
```

## Compatibilidad y fallos

Los campos adicionales se ignoran para permitir evolución aditiva. Métodos o variantes
desconocidos, tipos inválidos y JSON inválido cierran el canal con fallo, sin responder con
el mensaje original ni intentar recuperar correlaciones de datos malformados.

Una solicitud tipada puede recibir: `HANDSHAKE_REQUIRED`, `ALREADY_NEGOTIATED`,
`INCOMPATIBLE_VERSION`, `INVALID_REQUEST_ID` o `REQUEST_ID_OUT_OF_ORDER`. Todos cierran
esta sesión después de responder. Son rechazos de protocolo, no errores de una app.
En el host autorizado se añaden `UNAUTHORIZED` y `PERMISSION_DENIED`, que también cierran
la sesión. `shutdown` termina únicamente esa conexión; cerrar el host requiere su canal
privado de administración.
El ejecutable termina con código cero tras cierre normal o rechazo respondido; usa código
distinto de cero ante fallo de framing, I/O, timeout o argumentos.

El cliente comprueba correlación y variante de respuesta. Tras fallo o cancelación de una
solicitud queda inutilizable: no reutiliza un stream parcialmente consumido. No hay reintentos
implícitos. Cada reconexión exige nueva negociación.

Los cambios incompatibles requerirán otra versión. Antes de publicar un SDK, el contrato
se probará con al menos una capacidad real y se establecerá su política de estabilidad.
