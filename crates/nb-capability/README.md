# nb-capability

Biblioteca interna para ejecutar dentro de la aplicación propietaria. Coordina lectura,
escritura condicional y observación; la app conserva sus reglas y almacenamiento.

Estado: biblioteca implementada y probada con propietario temporal; Sound incorporó
su adaptador real y el host registra su recurso tras autorización. La evidencia de ese
recorrido está en `docs/developer/code-map.md`. No es un SDK público estable.

- [Contrato y API del propietario](../../docs/architecture/contracts/recursos.md).
- [Decisión de arquitectura](../../docs/adr/ADR-004-recursos-versionados.md).
- [Adaptación prevista de Sound](../../docs/architecture/integrations/nb-sound.md).
- Validación.

`StateOwner` define lectura consistente y escritura transaccional. `OwnedResource` comparte
la autoridad entre escritores locales y publica después del commit. `Subscription` agrupa
estados y no sustituye un historial de eventos de dominio. Ejecutar las operaciones síncronas
del propietario en hilos de trabajo.

La feature experimental `attachment` añade identidad Ed25519, desafío acotado y de un
solo uso, firma ligada a recurso/instalación/operaciones y redacción de registros.
Siete pruebas locales cubren identidad, caducidad, repetición, ampliación de permisos y
fallos de almacenamiento. Una prueba de identidad válida no concede permisos por sí sola.
El canal de adhesión, consentimiento y revocación en Sound siguen sin implementar;
véase [ADR-013](../../docs/adr/ADR-013-adhesion-persistente.md).
