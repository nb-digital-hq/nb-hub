# Contratos IPC

> **Estado:** Implementado.

nb-protocol define framing acotado, negociación, correlación y DTO versionados. nb-capability
se ejecuta en el propietario, no en una base central del hub. El control administrativo viaja
por el pipe privado del supervisor; los clientes reciben credenciales temporales y permisos exactos.

Fuentes normativas: [IPC v1](contracts/ipc-v1.md), [host](contracts/host-local.md),
[recursos](contracts/recursos.md), [registro](contracts/registro-local.md),
[adhesión](contracts/adhesion-local.md) y [bibliotecas compartidas](shared-libraries.md).
La referencia Rustdoc se extrae del código; no se exportan motores de dominio a los consumidores.
