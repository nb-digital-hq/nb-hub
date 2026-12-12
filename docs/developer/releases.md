# Publicación y firma

> **Estado:** Aplicable.

El repositorio canónico es nb-digital-hq/nb-hub. Manifiesto, feed y allowlist de actualización
apuntan a esa identidad. La firma debe seguir coincidiendo con distribution/hub.pub; cambiar
repositorio no autoriza sustituir la clave. Los secretos se configuran por stdin/custodia segura,
nunca en argumentos, commits o registros.

El [contrato editorial](../architecture/contracts/distribucion-hub.md) y los scripts de release verifican
versión, commit, artefactos, tamaños y firmas antes de crear un borrador. No se publican candidatos
fallidos. La migración Git conserva historial y tags; no traslada automáticamente Actions Secrets,
reglas, releases o incidencias. La auditoría de migración
registra qué se comprobó y qué no se transfirió.

### Actualización de una publicación existente

Si la etiqueta ya tiene una publicación, el workflow de distribución conserva la
publicación y entrega el lote verificado en el artefacto `hub-editorial`. El lote
incluye los paquetes, el manifiesto para el actualizador y `SHA256SUMS` con su
firma editorial. Quien publica comprueba la procedencia, la firma y las huellas
del lote antes de reemplazar los archivos de la publicación.
