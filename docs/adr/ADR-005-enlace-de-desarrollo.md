# ADR-005: primer enlace con un propietario real

> **Estado:** Aceptado.
> Alcance y evidencia: se conservan las notas de implementación y plataforma del acta.

Fecha: 2026-11-11. Estado: adoptado para desarrollo; no constituye registro general de apps.

## Contexto y decisión

La integración aprobada por mantenimiento (ADR-013 de Sound) necesita comprobar la autoridad real
antes de construir el catálogo y encaminamiento del host. Sound conserva su proceso Tauri,
el motor, las copias y el protocolo móvil. Sus registros de depuración usan stdout.

Se extrae el transporte local existente a `nb-protocol::local`, habilitado por feature.
El host conserva sus sesiones y política de permisos. `nb-capability::port`, también
opcional, expone un único recurso compartido con los comandos nativos del propietario.
No se duplica el transporte ni se usa stdout de Sound como RPC.

`nbctl sound-check` inicia explícitamente un binario conocido con datos temporales, entrega
sesión/credencial por stdin privado y mantiene esa tubería abierta. El cliente comprueba
UID/SID y PID del hijo antes de transmitir la credencial. El puerto solo concede acceso al
recurso inyectado; no acepta nombres de otros recursos, rutas ni comandos arbitrarios.

El endpoint desaparece al cerrar el supervisor o cumplir 15 minutos. La aplicación sigue
viva. No se habilita por defecto: Sound independiente no abre este puerto.

## Límites y consecuencias

Es un recorrido de integración de desarrollo, con una credencial para lectura, escritura
y observación de la frecuencia. No ofrece consentimiento de producto, permisos separados
por operación, registro autenticado de instalaciones ni revocación individual de clientes.
El host sigue con catálogo vacío. No se presenta como sustituto de esa política ni como
emparejamiento Mesh. El consentimiento y autenticidad de binarios instalados deben resolverse
antes de ofrecerlo desde una interfaz de producto.

Las bibliotecas se exportan selladas con su configuración de rustfmt, para que el formato
del consumidor no cambie el contenido aprobado. Sound verifica el inventario sin depender
de una carpeta vecina. Véanse [contrato](../architecture/contracts/puerto-de-desarrollo.md) y
validación.
