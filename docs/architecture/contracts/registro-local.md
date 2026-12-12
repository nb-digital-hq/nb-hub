# Registro y encaminamiento local de propietarios

> **Estado:** Aplicable.

Implementado y comprobado en Linux con NB Sound, NB Books y NB SelfCare. [ADR-006](../../adr/ADR-006-host-y-escritorio.md).
No es descubrimiento automático de instalaciones ni NB Mesh.

## Autoridad y arranque

El escritorio inicia `nb-service --host` como hijo. Su tubería heredada es el único canal
administrativo. El supervisor inicia el binario seleccionado de Sound después del
consentimiento y entrega su bootstrap privado. El host comprueba el endpoint, UID/SID,
PID esperado y clave de recurso recibida del propietario antes de registrar el vínculo.

`RegisterOwner`: clave completa, sesión, credencial y PID, solo por el canal administrativo.
`UnregisterOwner`: retira esa clave. Máximo 16 vínculos; registrar otra autoridad para la
misma clave sustituye el vínculo anterior. Las revisiones de la época anterior no son válidas.
Un nombre de app o una ruta elegida no demuestran procedencia editorial del binario.

El registro mantiene endpoint/credencial/PID en memoria, sin abrir la base de Sound. No
persiste preferencias, instantáneas ni comandos. La aplicación conserva la transacción.

## Permisos del consumidor

`ReadResource(key)`, `ChangeResource(key)` y `ObserveResource(key)` son independientes.
La clave incluye aplicación, instalación, capacidad, versión mayor y recurso. Un permiso
para una instalación no sirve para otra. `ListCapabilities` requiere su propio permiso;
el catálogo además oculta recursos que el consumidor no puede leer.

El catálogo expresa registros autorizados, no una garantía de disponibilidad permanente.
Una consulta puede responder `Unavailable` si el propietario se detuvo o perdió su enlace.
La UI distingue autorización de estado confirmado y nunca confirma un valor desde el catálogo.

La autorización se comprueba antes del despacho y antes de enviar una respuesta. Una
revocación impide nuevos despachos/respuestas, incluso en conexiones existentes. No revierte
una escritura que ya estaba ejecutándose: el resultado se reconcilia con el propietario.

## Operaciones del host

| Operación | Entrada | Resultado |
| --- | --- | --- |
| `read_resource` | Clave | Instantánea o fallo tipado |
| `change_resource` | Clave, revisión esperada y comando | Aplicado/sin cambios/conflicto o fallo tipado |
| `observe_resource` | Clave, revisión conocida y espera hasta 5000 ms | Última instantánea, sin cambios o fallo tipado |

Se conserva negociación, framing, IDs y límites del IPC interno v1. Los tipos de respuesta
se validan contra la operación. `Operation` redacta sus datos en Debug; las instantáneas
ocultan valores. No se exponen errores de SQLite ni secretos del registro.

Cada despacho abre un cliente autenticado con el propietario, valida la clave recibida y
lo cierra después. Ante fallo de transporte de una escritura se devuelve `ResultUnknown`;
no se reenvía. Observar agrupa estados y no reemplaza un historial de eventos.

## Ciclo de vida y límites actuales

El escritorio revoca y retira el recurso al desconectar. Cerrar el Hub elimina host y
canales privados; Sound conserva su ventana y funcionamiento independiente. Las concesiones
y el puerto propietario caducan tras 15 minutos sin renovación. Con un propietario que
negocia versión 2, el escritorio renueva ambos por sus canales privados a mitad de vigencia,
sin cambiar permisos ni recuperar concesiones caducadas. Los propietarios anteriores
conservan el límite de 15 minutos. Un fallo de renovación retira el enlace; un canal
administrativo incierto elimina el host para no conservar permisos residuales.
Se requiere autorización nueva tras caducidad, revocación o pérdida del supervisor.
La reconexión a una instancia abierta se rige por el [contrato de adhesión local](adhesion-local.md).

El supervisor detecta pérdida del host y descarta su autorización. Puede iniciar un host
nuevo; no repite escrituras ni restaura permisos implícitamente. En Linux y Windows, Hub comprueba si
el ejecutable seleccionado ya está abierto antes de lanzar otra copia. Si la instancia
es heredada, `Conectar` informa que la aplicación ya está en ejecución. Si debe iniciar un
propietario heredado, Hub espera hasta 30 segundos en la negociación. En Windows el
supervisor y los procesos hijos se lanzan sin consola, conservando los canales
redirigidos del bootstrap. La validación con instaladores de Windows sigue pendiente.
