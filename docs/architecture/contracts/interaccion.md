# Interacción bidireccional entre aplicaciones y hub

> **Estado:** Aplicable.

Implementado mediante el [host registrado](registro-local.md) para las capacidades que
anuncian NB Sound, NB Books y NB SelfCare. Una capacidad nueva necesita su adaptador y su
autorización.

## Unidad de integración

Una capacidad identifica una función concreta, su app propietaria, dispositivo, instalación,
versión, operaciones admitidas, permisos y disponibilidad. El hub ofrece únicamente lo que
el proveedor anuncia y lo que el consumidor está autorizado a utilizar.

La versión del transporte y la de cada capacidad son independientes. Antes de ejecutar se
negocia compatibilidad; una operación desconocida se rechaza sin efectos secundarios.

## Consulta, comando y notificación

- **Consulta:** obtiene una instantánea del estado confirmado por su propietario.
- **Comando:** solicita una operación. La app valida permisos, datos y precondiciones antes
  de ejecutarla y persistir lo que corresponda.
- **Notificación:** informa del estado confirmado o invalida una instantánea para consultarla
  de nuevo. No es una orden que los receptores deban reenviar.

Los cambios originados dentro de la app y los solicitados externamente deben pasar por la
misma lógica de dominio y producir notificaciones equivalentes tras su confirmación.
El adaptador no añade una segunda implementación ni escribe directamente sus preferencias.

## Ejemplo: frecuencia de respaldos de Sound

1. El hub consulta la capacidad disponible de Sound y su estado real.
2. El usuario solicita cambiar de 1 a 7 días para esa instalación.
3. El hub muestra la solicitud en curso; no presenta todavía el cambio como guardado.
4. Sound valida y guarda mediante su lógica existente.
5. La respuesta devuelve el estado confirmado y su revisión. Sound notifica el cambio.
6. El hub y la interfaz abierta de Sound reflejan ese estado.
7. Si el usuario vuelve a cambiarlo desde Sound, el hub recibe la actualización.

No se acepta éxito cuando Sound está detenido o no responde. El primer contrato no admite
colas de escritura desconectada: se permite reintentar tras reconciliar el estado.
Si una operación futura puede arrancar la app, su consentimiento y resultado serán explícitos.

## Orden, concurrencia y reconexión

`nb-capability` define los siguientes mecanismos, que el adaptador de cada app expone de
forma autorizada:

- Identificador de solicitud para correlacionar comandos y respuestas.
- Revisión opaca del estado por propietario y ámbito, válida solo para esa instancia de
  autoridad; no se comparan revisiones de apps distintas ni se usa el reloj de pared como orden.
- Comprobación de la revisión esperada y escritura atómica en el propietario. Un conflicto
  devuelve el estado actual y permite al usuario decidir; no sobrescribe silenciosamente.
- Notificaciones emitidas después de persistir. Las revisiones permiten descartar duplicados
  y detectar que hay que consultar de nuevo.
- Instantánea y suscripción sin ventana de pérdida de cambios: el proveedor debe permitir
  reanudar desde una revisión o detectar la discontinuidad y repetir la consulta.
- Al reconectar o reiniciar una autoridad, invalidar lo necesario y reconciliar. Un cambio
  de instancia o restauración no puede confundirse con una revisión antigua del mismo flujo.

No se presupone entrega exactamente una vez. Asignar una frecuencia es idempotente en su
valor, pero un reintento antiguo tampoco puede sobrescribir un cambio posterior. Se requieren
precondiciones de revisión. Las operaciones no idempotentes necesitan además deduplicación
durable o consulta de resultado antes de permitir reintentos automáticos.

## Fallos y experiencia de usuario

Distinguir al menos: aplicación no disponible, capacidad ausente, versión incompatible,
permiso denegado, entrada inválida, conflicto, fallo de persistencia y resultado desconocido.

Un timeout no demuestra que la operación haya fallado: puede haberse confirmado antes de
perderse la respuesta. Se consulta el estado o el resultado antes de reenviar. Las tareas
largas distinguen aceptación, progreso y finalización; aceptar no equivale a completar.

La interfaz diferencia estado confirmado, solicitud en curso y caché desactualizada.
La propagación ocurre sin recarga manual cuando existe conexión; su latencia se medirá en
la integración. No se promete efecto instantáneo en un dispositivo suspendido o desconectado.

## Seguridad

Autenticar al proveedor y al consumidor y autorizar cada operación en el propietario.
El identificador declarado de una app no constituye prueba de identidad. Restringir acceso
al canal local y no confiar únicamente en estar en localhost o en la misma red.

Validar mensajes, límites de tamaño, plazos y presión de colas. No transportar SQL, comandos
de shell ni rutas arbitrarias como mecanismo genérico. Los permisos para archivos deberán
preservar la selección y las restricciones del propietario.

Los registros operativos podrán contener códigos y correlaciones sin secretos ni contenido
de usuario. La sincronización remota de datos es otro contrato: este flujo local no determina
automáticamente cómo resolver conflictos entre dispositivos.
