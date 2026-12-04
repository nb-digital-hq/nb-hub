# Empaquetado

> **Estado:** Aplicable.

`node scripts/build-preview.mjs` construye el frontend integrado y copia Hub, nb-service
y nbctl vecinos. Es una vista previa, no un instalador firmado ni una release publicada.
Los paquetes deben incluir LICENSE, NOTICE y avisos completos de terceros.

El [contrato de distribución Hub](../architecture/contracts/distribucion-hub.md) fija ocho formatos
y su inventario editorial. Los [contratos administrados](../architecture/contracts/instalaciones.md) gobiernan
binarios de otras apps sin migrar sus datos. Cada formato exige su consumidor empaquetado y
validación nativa correspondiente antes de anunciar disponibilidad.
