# ADR-004: recursos versionados en la aplicación propietaria

> **Estado:** Aceptado.
> Alcance y evidencia: se conservan las notas de implementación y plataforma del acta.

Estado: aceptado. Contrato interno y biblioteca de propietario, sin ruta de dominio en el host.
Fecha: 2026-11-11.

## Alcance y propiedad

Se añade `nb-capability`, biblioteca Rust independiente de Tauri, para coordinar recursos
en el proceso de su aplicación propietaria. El Hub no instala un proveedor de prueba,
no anuncia Sound como conectado y no abre su base. El host conserva catálogo vacío hasta
que exista registro, autorización y adaptador real.

La biblioteca implementa coordinación, revisiones y observación. La aplicación implementa
la lectura consistente y la escritura condicional en su propia transacción. Validación,
persistencia y efectos de dominio permanecen allí. SQLite es dependencia solo de las pruebas;
la biblioteca no impone un motor de persistencia a las apps.

## Identidad y revisión

Un recurso local tiene app, instalación, capacidad, versión mayor y un identificador de
recurso. Son identificadores declarativos, no credenciales ni rutas. El dispositivo es
implícito en la conexión local; Mesh deberá añadir su ámbito remoto sin reinterpretar IDs.

Su revisión contiene una época aleatoria de autoridad de 128 bits y una secuencia entre
0 y 2^53-1. La época se genera al crear/reinicializar el recurso en el propietario; nunca
se restaura desde una copia. La secuencia se lee y persiste junto al dato por el adaptador.
No se compara orden entre épocas. Reiniciar/reabrir tras restauración cambia la época:
una revisión antigua no vuelve a ser válida aunque reaparezcan el mismo valor y contador.

## Escritura condicional

La biblioteca serializa el acceso local al propietario. Lee su estado consistente y
rechaza revisiones obsoletas. El adaptador vuelve a comprobar la secuencia dentro de su
transacción de escritura para cubrir otros escritores de la base.

Resultado: aplicado con secuencia superior, sin cambios con la misma secuencia, o conflicto
con estado actual. Un fallo no se convierte en éxito. Si el resultado del commit es
desconocido, se publica indisponibilidad y se exige reconciliar mediante lectura.
No hay reintentos implícitos ni garantía de ejecución exactamente una vez.

Todos los escritores legítimos del recurso deben participar en ese contrato. La biblioteca
no puede corregir por sí sola una app que escriba el dato sin actualizar su secuencia.
Una secuencia que retrocede o un valor distinto con igual secuencia dispara un fallo de
contrato y deja el recurso bloqueado hasta reinicialización explícita con época nueva.

## Observación

Instantánea y suscripción se establecen bajo la misma exclusión mutua. Publicar ocurre
después de que el adaptador confirme la persistencia. Se usa `tokio::sync::watch`: mantiene
solo el estado más reciente y agrupa cambios si el consumidor es lento. No es un historial
de eventos, un mecanismo de sincronización ni un canal apropiado para contabilizar pagos.

Una suscripción puede recibir estado confirmado o indisponibilidad. La siguiente lectura
correcta reconcilia un fallo transitorio. La reinicialización publica nueva época incluso
si el dato coincide. Al desaparecer el propietario, la espera de cambios termina con error.

Las operaciones del adaptador son síncronas y se ejecutan en hilos de trabajo, nunca en
el hilo de interfaz ni en el event loop del servicio. No se mantienen locks cruzando await.

## Sound y validación

La primera proyección es la frecuencia de respaldo. Carpeta, última copia y restauración en
curso no se mezclan en su revisión. La adaptación mantiene la validación 0/1/7/30 en la app, añadir revisión transaccional y llevar su interfaz y el
adaptador externo por la misma escritura. El formato de respaldo y el protocolo móvil
se conservan. Cada [integración](../architecture/integrations/nb-sound.md) documenta su adaptador.

Se verifica con un propietario de ensayo sobre SQLite temporal, incluyendo transacciones,
fallos de commit, concurrencia, reapertura y observación. Ese ensayo no sustituye la prueba
con Sound y no se registra en el catálogo de producto.
