# Host local supervisado

> **Estado:** Aplicable.

Implementado para Unix (Linux y macOS) y Windows. Comprobado de extremo a extremo en Linux;
en Windows y macOS lo cubre la CI nativa.

## Canales y autoridad

`nb-service` sin argumentos ofrece la sesión privada por stdin/stdout. `nb-service --host` inicia
el host persistente: socket Unix en Linux/macOS y named pipe en Windows.
Solo otras plataformas no contempladas responden `PERSISTENT_HOST_UNSUPPORTED` y código 2.

El host tiene dos canales separados:

| Canal | Quién accede | Operaciones |
| --- | --- | --- |
| stdin/stdout heredado | Supervisor que lo creó | Emitir, renovar y revocar autorizaciones; cerrar el host |
| Socket Unix o named pipe privado | Clientes del mismo usuario con credencial vigente | Negociar IPC v1 y ejecutar operaciones permitidas |

Todos los mensajes usan el [framing IPC v1](ipc-v1.md). El supervisor entrega la ruta, el
PID del host que inició y las credenciales a cada cliente por un canal privado; ese reparto
a Sound se implementa desde el supervisor de escritorio tras consentimiento. No se permiten secretos por argumentos, entorno ni archivos.

## Arranque y control del supervisor

Al arrancar, el host envía espontáneamente un `HostReady` con el campo `endpoint`, ruta
del endpoint recién creado. No contiene una credencial ni es un anuncio público. El PID
esperado se obtiene del proceso hijo iniciado por el supervisor, no de esta respuesta.

Después acepta solicitudes con IDs enteros crecientes en el mismo rango de IPC v1.
Los IDs administrativos son independientes de los IDs de cada cliente.

```json
{"id":1,"method":"grant","params":{"principal":"nb.hub.development","permissions":["ping"]}}
```

Respuesta de emisión: `id`, `status: granted` y objeto `data` con `grant_id`, `credential`
y `expires_in_seconds: 900`. El secreto es hexadecimal minúsculo de 64 caracteres,
generado por el host. Solo debe deserializarse y entregarse al destinatario autorizado.
Su representación `Debug` se redacta incluso dentro de mensajes administrativos.

Los principales tienen entre 1 y 64 caracteres: minúsculas ASCII, dígitos, punto, guion o
guion bajo. Son etiquetas asignadas por el supervisor; no verifican marca o procedencia.

Permisos disponibles: `ping`, `list_capabilities`. La lista no puede estar vacía; los
duplicados se consolidan. Métodos y permisos desconocidos son errores de deserialización.

```json
{"id":2,"method":"revoke","params":{"grant_id":1}}
```

```json
{"id":2,"status":"revoked"}
```

```json
{"id":3,"method":"shutdown"}
```

```json
{"id":3,"status":"shutting_down"}
```

Rechazos administrativos: `status: error`, `data: {"code": ...}`. Códigos:
`INVALID_REQUEST_ID`, `INVALID_PRINCIPAL`, `INVALID_PERMISSIONS`, `GRANT_LIMIT`,
`GRANT_NOT_FOUND`, `ENTROPY_UNAVAILABLE`. Un ID inválido cierra el host tras responder;
los demás rechazos de operación permiten continuar. Mensajes malformados, EOF o fallo de
escritura terminan el canal de control y el host.

Límites: hasta 128 autorizaciones activas, caducidad monotónica de 15 minutos y emisión
solo desde el supervisor. Los IDs de autorización no se reutilizan dentro de la instancia;
tras reinicio no sobreviven ni IDs válidos ni credenciales.

El supervisor puede enviar `{"id":4,"method":"renew","params":{"grant_id":1}}`.
La respuesta es `{"id":4,"status":"renewed","data":{"expires_in_seconds":900}}`.
Solo una concesión vigente puede renovarse; principal, permisos y credencial no cambian.
IDs desconocidos, caducados o revocados devuelven `GRANT_NOT_FOUND`. Los clientes del socket
no disponen de esta operación. El plazo usa reloj monotónico y comienza al admitir la
renovación. No se restaura una concesión por reiniciar el host. Véase [ADR-009](../../adr/ADR-009-sesiones-renovables.md).

## Conexión del cliente

1. En Unix, validar directorio real 0700 y socket real 0600 del usuario efectivo. En Windows,
   admitir únicamente el nombre local `\\.\pipe\nb-` seguido de 32 caracteres hexadecimales.
2. Conectar y verificar UID/SID y el PID esperado del servidor antes de transmitir el secreto.
   El PID esperado procede del supervisor, no de un campo declarado por el servidor.
3. Enviar un frame `Authenticate`: objeto con el campo `credential` recibido por canal privado.
4. Recibir `{"status":"authenticated"}` o `{"status":"rejected"}`. Rechazo cierra la sesión.
5. Negociar IPC v1 con `hello`. La credencial no cambia la versión del contrato IPC.
6. Ejecutar únicamente operaciones permitidas. La política se revisa antes de cada una.

El servidor también comprueba el UID/SID del cliente. En Windows la DACL es protegida,
con propietario y permiso explícitos para el SID del usuario, clientes remotos rechazados
y handles no heredables. No recibe un `app_id` que pueda usarse
para autoproclamarse Sound, Books o Hub. La asociación con un principal procede del
registro de autorización, no del mensaje del cliente.

Una credencial desconocida, caducada o revocada produce el mismo rechazo de autenticación.
Un frame de autenticación malformado cierra sin devolver el contenido ni emitir logs.

Ya en IPC v1, una credencial revocada/caducada produce `UNAUTHORIZED`; una operación sin
permiso produce `PERMISSION_DENIED`. Ambos responden y cierran la conexión. Su comprobación
es el punto de admisión de la operación: revocar no deshace una operación ya admitida.

`shutdown` en IPC v1 solo cierra esa sesión. No requiere un permiso administrativo ni
permite terminar el host. Después de un fallo, el cliente descarta su conexión; un nuevo
intento vuelve a autenticar y negociar.

## Recursos, cierre y protección

Hasta 16 sesiones aceptadas simultáneamente. Autenticación, negociación y escritura tienen
5 s cada una; después, 60 s por lectura incluyendo inactividad. Al completar una sesión
se libera su plaza. El backlog adicional depende del SO.

El canal del supervisor puede permanecer inactivo mientras trabaja con clientes. Su EOF
termina el host y cancela las sesiones. En Unix elimina su socket e intenta eliminar solo
el directorio creado, sin borrar recursivamente archivos ajenos. En Windows libera los
handles del pipe; no hay archivos/directorios temporales del transporte.

En Windows, cerrar una sesión conserva el extremo servidor hasta EOF del cliente o un
plazo de 5 segundos para permitir consumir la respuesta final. Se evita el flush bloqueante
de consumo remoto. El cliente usa SECURITY_IDENTIFICATION y no concede impersonación plena.
La biblioteca interna `host::connect` requiere ahora ruta, credencial y PID esperado.

El aislamiento y los límites del modelo de amenazas están en [ADR-002](../../adr/ADR-002-host-local-autorizado.md)
y [ADR-003](../../adr/ADR-003-transporte-windows.md).
Firmas de ejecutables, registro de instalaciones, confianza persistente y permisos de datos de
dominio pertenecen a sus propios contratos: [instalaciones](instalaciones.md),
[adhesión](adhesion-local.md) y [registro](registro-local.md).

## Registro de recursos

El canal administrativo incorpora registro y retirada de propietarios comprobados. Los
clientes pueden consultar/cambiar/observar solo claves autorizadas; el catálogo se filtra.
Véase el [contrato de registro](registro-local.md), que amplía este contrato interno sin
convertir la credencial temporal en prueba de procedencia editorial del ejecutable.
