# Modelo de amenazas

> **Estado:** Aplicable.

| Frontera | Defensa | Evidencia propietaria |
| --- | --- | --- |
| Consumidor local | Proceso esperado, credencial temporal, permisos exactos y revocación | [Host](../architecture/contracts/host-local.md) |
| Propietario | Prueba de identidad y consentimiento persistente | [Adhesión](../architecture/contracts/adhesion-local.md) |
| Distribución | Ancla editorial, tamaño, hash, firma, antirollback y exclusión | [Catálogo](../architecture/contracts/catalogo-remoto.md) |
| Mesh | TLS autenticado, código bilateral, invitación de un uso y tombstones | [ADR-015](../adr/ADR-015-mesh-minimo.md) |
| Modelos/respaldo/puertos | Catálogo fijado, AEAD, custodia separada y fallo cerrado | [ADR-016](../adr/ADR-016-recursos-locales-y-puertos.md) |

No se promete aislamiento frente a malware con la misma autoridad de usuario ni frente al
administrador del sistema. Una biblioteca criptográfica estándar no equivale a una auditoría externa.
Cualquier infraestructura remota necesita su propio modelo de amenazas antes de conectarse.
