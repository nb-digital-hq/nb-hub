# NB Cloud / NB Turbo — puertos desacoplados v1

> **Estado:** Aplicable.

Implementados los tipos IPC, los traits, el estado seguro y la estimación y las colas
**locales**. La versión 1.0 no incluye conectores remotos: no hay endpoints, pagos, saldos,
servidores activos, subidas ni trabajos remotos.

## Identidad y estado

El uso local es gratuito y no requiere token. El token anónimo estilo Mullvad es una
cadena de 16 dígitos ASCII, sin espacios; se rechaza el valor de todos ceros. Esta es
validación sintáctica de nuestro puerto v1: no autentica una cuenta Mullvad ni garantiza
saldo o aceptación por un servicio. No se solicita nombre, correo ni telemetría.

El token solo vive en memoria protegida o, con consentimiento separado, en el llavero
nativo (`NB Infrastructure Anonymous v1`). No se imprime ni se incluye en las colas,
preferencias, errores o respuestas de estado. La UI borra el campo al enviarlo. El estado
solo indica presencia/custodia. Guardarlo no establece ninguna conexión remota.
`ports_load` desbloquea explícitamente el token desde el llavero sin revelarlo.
`tokenPresent` solo es verdadero si hay un token cargado en memoria; `tokenPersisted`
registra la custodia. Tras reiniciar se muestran como estados distintos.
`ports_forget` elimina custodia y memoria; la UI requiere confirmar que se conserva
una copia del token antes de retirarlo. La referencia del llavero es propia de esta
instalación y no se comparte con Mesh, adhesión local, distribución ni la Llave Soberana.

## Estimación antes de consentimiento

`EstimateInput` v1: `app`, `service` (`cloud`/`turbo`), `bytes` y `local_free_bytes`.
Se admiten las seis apps pilares y Hub; indicar una app no la registra como integrada.
El volumen estimado debe ser positivo y como máximo 1 TB decimal.

`Estimate` v1: `schema`, `id`, `app`, `service`, `bytes`, `fixedGbTier`,
`offloadRecommended` y `remoteConfigured:false`. El ID es SHA-256 del JSON canónico que
serializa la estructura Rust; los consumidores deben reutilizar la respuesta recibida,
no implementar un serializador distinto para construir IDs. No hay precio ni saldo supuesto.
Para Cloud los tramos locales fijos v1 son 10, 100 y 1000 GB decimales; se elige el menor
que cubre los bytes. Son unidades del contrato, no productos comerciales ni tarifas activas.
Turbo no tiene tramo de almacenamiento. Toda estimación incluye una sola app; el desglose
real de pendientes se obtiene agrupando las solicitudes por su `app`.

Smart Offloading v1 solo recomienda liberar espacio cuando los bytes superan el espacio
libre menos 1 GB de reserva. No selecciona datos privados, elimina archivos ni supone que
haya subido una copia. Liberar espacio local requeriría prueba de copia remota,
verificación de integridad y consentimiento, conservando una recuperación comprobable.

`enqueue` vuelve a calcular la estimación de los mismos parámetros, exige ID coincidente
y consentimiento explícito. Hasta 32 solicitudes `pending_local`, persistidas sin payload,
rutas privadas ni secretos. No son trabajos enviados a un servidor. Cambiar los parámetros
invalida el consentimiento anterior. La UI muestra bytes y aplicación antes de encolar.
`execute` devuelve siempre `PORT_REMOTE_NOT_CONFIGURED`, incluso con token guardado.
No hay reintentos de red, sincronización oculta ni telemetría en el arranque.

## Traits y consumidor IPC

`nb-ports::CloudPort::upload_ciphertext` admite una estimación y descriptor de **contenido
ya cifrado**. El implementador desconectado falla expresamente. La política Zero-Knowledge
requiere que un conector nunca reciba frase ni clave de descifrado; el cliente cifra
antes de subir y verifica al recuperar. Aun así, bytes, tiempos e identificador anónimo
pueden revelar metadatos: no se promete ocultar el tamaño de los objetos.

`nb-ports::TurboPort::submit_ephemeral` recibe estimación, descriptor de entrada,
consentimiento y `EphemeralTask` v1 (`schema`, `app`, `operation`, `request_id`,
`expires_at`, `max_output_bytes`). La operación la declara la app; la versión 1.0 no anuncia ninguna.
El puerto incluye cancelación y recogida de resultado por app/job; los tres métodos
rechazan siempre con `PORT_REMOTE_NOT_CONFIGURED` en el implementador desconectado.
Un conector debe validar app/bytes/consentimiento, caducidad y límites antes de
consumir el descriptor. Esto separa procesamiento de almacenamiento. Zero-Retention
es requisito del trabajador remoto: borrado al completar/cancelar/expirar, sin logs de payload
ni reutilización de datos. El procesamiento remoto puede necesitar contenido descifrado;
no se le atribuye Zero-Knowledge por usar el mismo token. Un conector exige consentimiento
sobre el contenido concreto, límites, caducidad y evidencia de la política del proveedor.
Sin un servidor conectado no hay retención remota que certificar.

`Operation::EstimateInfrastructure { input }` requiere
`Permission::EstimateInfrastructure { app }`. Responde `InfrastructureEstimate` o
`InfrastructureUnavailable`; no permite gestionar tokens, colas ni secretos de otra app.
`nb-capability::infrastructure::OptionalInfrastructurePort` expone esa consulta al adaptador.
La administración usa `ConfigureInfrastructure` / `Infrastructure` por el canal privado.
`nb-protocol::infrastructure` define los enums/tipos v1; no añade un SDK de red al exportado
ligero de `nb-protocol` y `nb-capability`.

Conectar un proveedor requiere contrato explícito de autenticación, idempotencia,
cuotas, consentimiento, cancelación y pruebas reales. Los traits no autorizan inventar una
implementación ni cambiar silenciosamente la semántica de v1. Las apps mantienen su
funcionamiento offline aunque falten Hub, token o conectores.

Véase el [ADR-016](../../adr/ADR-016-recursos-locales-y-puertos.md).
