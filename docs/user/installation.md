# Instalación y vista previa

> **Estado:** Aplicable.

No confundas compilar fuentes, verificar una descarga e instalar un paquete publicado.
La disponibilidad editorial del Hub se consulta en el repositorio canónico; esta guía no
anuncia una release que no exista. La validación nativa de esta entrega corresponde a Linux.

Para una vista previa local: instala las dependencias de [desarrollo](../developer/setup.md),
ejecuta `node scripts/build-preview.mjs` y `./scripts/open-preview.sh`. El frontend está integrado;
no hace falta mantener Vite. Conserva Hub, nb-service y nbctl vecinos. Los contratos de
paquete y [actualización propia](../architecture/contracts/autoactualizacion-hub.md) gobiernan una
instalación distribuida. Windows/macOS requieren sus comprobaciones nativas.
