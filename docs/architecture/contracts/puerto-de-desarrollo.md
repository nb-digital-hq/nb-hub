# Puerto de desarrollo de un recurso

> **Estado:** Aplicable.

Implementado mediante la feature `local`, solo en compilaciones de desarrollo. Decisión: [ADR-005](../../adr/ADR-005-enlace-de-desarrollo.md).

## Arranque y autorización

El supervisor genera sesión aleatoria de 128 bits y credencial de 256 bits. Envía un único
`Bootstrap` en stdin heredado del hijo: sesión y credencial; máximo cinco segundos.
No se usan argv, variables de entorno, archivos ni logs para transmitir secretos.
`--nb-hub` solo habilita la lectura de ese bootstrap; no concede acceso por sí solo.
El hijo conserva SHA-256 de la credencial y compara en tiempo constante.

La sesión determina un endpoint privado: directorio 0700/socket 0600 en Unix, named pipe
con DACL de usuario en Windows. El cliente valida UID/SID y el PID esperado del hijo antes
de enviar secretos. El servidor verifica la identidad local del usuario; no autentica
por sí solo el ejecutable cliente. El poseedor del canal privado obtiene acceso al único
recurso suministrado al servidor. Credenciales y nombres de recurso no son intercambiables.

## Mensajes y límites

Frames JSON con longitud big endian de cuatro bytes, límite de 64 KiB y IDs crecientes
1..9007199254740991. Primera solicitud `hello` con versión 1 o 2 y credencial; la respuesta
correcta contiene la instantánea actual. Rechazar autenticación cierra la conexión.

| Método | Entrada | Respuesta correcta |
| --- | --- | --- |
| `read` | Ninguna | `snapshot` |
| `change` | Revisión esperada y comando del propietario | `change`: aplicado, sin cambios o conflicto |
| `observe` | Revisión conocida y espera 0..5000 ms | `snapshot` o `no_change` |
| `close` | Ninguna | `closed` y cierre |

Errores tipados usan `ResourceError`; no incluyen texto del almacenamiento. Se comprueban
correlación y tipo de respuesta. Timeout/cancelación invalidan al cliente: para reconciliar,
abrir otro y consultar. Nunca reenviar una escritura sin revisar su resultado real.

Lecturas/escrituras/suscripciones síncronas corren en hilos de trabajo. Observar combina
instantánea y suscripción del mismo recurso; puede agrupar estados intermedios y no pretende
ser un historial de eventos. Los cambios confirmados llegan después del commit del propietario.

Máximo 16 conexiones, negociación/I/O de cinco segundos, inactividad de 60 segundos y
vigencia del enlace de 15 minutos sin renovación. El cliente espera hasta diez segundos
por solicitud.

## Renovación privada

Aceptar `hello` 2 anuncia soporte del control de renovación. Si el propietario solo
acepta 1, el cliente abre otra conexión y negocia 1; ese enlace conserva el límite anterior.
La negociación no cambia el recurso ni autoriza permisos adicionales.

Tras el bootstrap, únicamente el supervisor envía `{"method":"renew"}` framed por
stdin heredado. Un frame completo válido reinicia el plazo de 900 segundos. No hay una
operación de renovación accesible a los clientes del puerto. EOF, error de control o
caducidad terminan el enlace y sus sesiones; Sound sigue abierto. Una lectura parcial
no reinicia el plazo. La renovación no altera valores, revisiones ni suscripciones.
[Decisión y límites](../../adr/ADR-009-sesiones-renovables.md).
