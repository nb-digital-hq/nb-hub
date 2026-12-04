# Recursos versionados: contrato interno

> **Estado:** Aplicable.

Modelos, biblioteca y encaminamiento del servicio implementados para los propietarios reales.

## Frontera

`nb-protocol::capability` define tipos serializables. `nb-capability` coordina recursos en
el proceso de la app, mediante `StateOwner`. No contiene SQL ni reglas de Sound, no abre
su base y no incorpora proveedores al catálogo. El host sigue exponiendo únicamente sus
operaciones de recursos mediante [registro privado](registro-local.md). El
[puerto de desarrollo](puerto-de-desarrollo.md) conserva el enlace hacia el propietario.

La autorización de proveedor/consumidor es responsabilidad del adaptador y el host. Tener
una clave de recurso o una revisión no otorga permiso. El contrato del host separa
lectura, cambio y observación para la clave completa de cada recurso.

## Identidad y formato

`ResourceKey`: `app_id`, `installation_id`, `capability_id`, `major_version` y `resource_id`.
Los identificadores son de 1 a 128 caracteres ASCII minúsculos, dígitos, punto, guion y guion
bajo. Deben ser opacos o técnicos, sin títulos, rutas ni contenido personal. La versión
mayor es un entero de 1 a 65535. El ámbito dispositivo es el de la conexión local; no hay
registro de identidad Mesh en esta etapa.

`Revision` contiene `epoch`, hexadecimal minúsculo de 32 caracteres, y `sequence`, entero
entre 0 y 9007199254740991. Se valida también al deserializar. La secuencia no se compara
entre épocas distintas. Al agotarse, se rechaza la escritura; nunca se desborda. Recuperar
exige que el propietario restablezca su metadata y reinicialice con época nueva.

Ejemplo de instantánea **de ensayo**, sin correspondencia con una app registrada:

```json
{
  "key": {
    "app_id": "nb.test",
    "installation_id": "fixture",
    "capability_id": "counter",
    "major_version": 1,
    "resource_id": "primary"
  },
  "revision": {"epoch": "00000000000000000000000000000000", "sequence": 1},
  "value": 10
}
```

La época del ejemplo es ilustrativa; en ejecución se genera con entropía del SO. La app
determina el esquema de `value` y el comando. `Snapshot` redacta el valor en Debug; su JSON
sí contiene el dato y debe viajar solo por canales autorizados. El límite del framing se
aplicará al serializar respuestas del adaptador; la biblioteca no limita por sí sola el
tamaño en memoria del valor del propietario.

## API de la aplicación propietaria

| API | Responsabilidad |
| --- | --- |
| `StateOwner::read` | Leer valor y secuencia de una misma instantánea consistente |
| `StateOwner::compare_and_set` | Revalidar la secuencia y guardar dato/revisión en la misma transacción |
| `OwnedResource::new` | Leer estado real y generar una época nueva |
| `OwnedResource::read` | Reconciliar con el propietario y devolver estado confirmado |
| `OwnedResource::compare_and_set` | Rechazar revisión obsoleta y coordinar la operación del propietario |
| `OwnedResource::subscribe` | Devolver instantánea y suscripción sin ventana de pérdida local |
| `OwnedResource::reinitialize` | Sustituir el adaptador tras reapertura controlada y generar época nueva |

La biblioteca es síncrona salvo la espera de notificaciones. La persistencia debe ejecutarse
en hilos de trabajo con sus propios límites de espera. No cancela una transacción porque
el consumidor deje de esperar. Los clones de `OwnedResource` comparten una autoridad y un
canal de publicación; los escritores de la app deben usar esa misma instancia.

El adaptador recibe `Sequence` y devuelve uno de estos resultados:

- `Commit::Applied`: commit confirmado, secuencia estrictamente superior a la esperada.
- `Commit::Unchanged`: no hubo cambio, mismo valor y secuencia.
- `Commit::Conflict`: otro escritor confirmó una secuencia superior; devuelve estado actual.

La biblioteca devuelve `ChangeResult` equivalente, incluyendo la instantánea y época.
En JSON, la forma es `{"status":"applied|unchanged|conflict","data": <snapshot>}`; el
texto con barras indica alternativas, no un valor literal de protocolo.

## Fallos y observación

`OwnerError` distingue entrada inválida, persistencia fallida, resultado desconocido,
indisponibilidad y secuencia agotada. La biblioteca los traduce a códigos `ResourceError`.
No se devuelve un éxito optimista ni se reenvía una escritura automáticamente.

Una entrada inválida no publica un cambio. Los demás fallos del propietario publican
`ResourceEvent::Unavailable`. La lectura correcta posterior publica `Confirmed`, incluso
si el valor/revisión coincide con el último conocido. Un resultado desconocido requiere
consultar: puede existir un commit real cuya respuesta no llegó.

Secuencia regresiva, dato distinto con igual secuencia o resultado incoherente del adaptador
producen `OWNER_CONTRACT_VIOLATION`. El recurso queda bloqueado hasta reinicialización.
La biblioteca no arregla ni revierte una escritura que el adaptador haya confirmado mal.
La exclusión usa un mutex: si el código del propietario provoca panic y lo envenena, las
llamadas posteriores fallan con `SYNCHRONIZATION_ERROR`; esta biblioteca no es aislamiento
de procesos ni sustituye el tratamiento de panic del propietario.

La suscripción usa `watch`: conserva el último estado, puede agrupar intermedios y mantiene
memoria acotada respecto al número de cambios. `Subscription::next` espera una publicación;
al desaparecer el productor termina con indisponibilidad. Una instantánea confirma un dato
persistido, no demuestra por sí sola que una conexión siga viva. El adaptador debe reflejar
la disponibilidad del transporte por separado.

No hay replay durable, entrega exactamente una vez, eventos contables, sincronización P2P
ni actualización del índice global. Un escritor externo que actualice dato y secuencia
se detecta al reconciliar; no genera por sí solo una notificación inmediata en este proceso.

## Reinicio, restauración y versiones

La secuencia se persiste con el dato. La época vive en la autoridad y cambia al construir
o reinicializar el recurso. Una copia antigua puede traer valor y secuencia antiguos, pero
no reactiva una época anterior. La restauración debe coordinarse con el propietario y
reabrir/reinicializar explícitamente; no se permite restaurar archivos por debajo de un
adaptador abierto. `reinitialize` no restaura datos ni reinicia la secuencia por sí misma.

El contrato es experimental hasta validar el adaptador real. La versión del transporte,
la versión mayor de capacidad, la revisión del recurso y el esquema de almacenamiento
de la app son conceptos independientes.
