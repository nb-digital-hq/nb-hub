# Respaldos ciegos

> **Estado:** Implementado.

BIP-39 conserva la recuperación offline; HKDF separa claves por contenedor y AEAD autentica
manifiesto, bloques y terminador. La custodia nativa es opcional. Restaurar no sobrescribe
archivos existentes ni ejecuta migraciones de bases de apps.

La fuente normativa es [respaldos v1](contracts/respaldos.md). El intercambio snapshot/delta con
los propietarios está definido en el contrato y ninguna app lo anuncia en la versión 1.0. Los
trabajos locales cancelables mantienen la diferencia entre exportación recuperada y restauración confirmada por una app.
