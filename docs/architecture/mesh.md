# Mesh y confianza local

> **Estado:** Implementado.

El nodo usa identidad separada, TLS 1.3/Ed25519, invitaciones de un uso y consentimiento bilateral.
mDNS solo descubre candidatos. Revocar conserva un tombstone y corta sesiones; cambiar de
dirección no cambia la clave esperada. El alcance implementado es presencia de Hub.

[Contrato y límites](contracts/mesh.md), [ADR-015](../adr/ADR-015-mesh-minimo.md) son las fuentes detalladas. No se anuncia sincronización
de datos de las apps ni cliente móvil físico probado por existir este transporte.
