# Convención de commits

> **Estado:** Aplicable.

Usa Conventional Commits con ámbito y verbo concreto: `feat(mesh): ...`, `fix(distribution): ...`,
`docs(architecture): ...`. No incluyas emojis, secretos ni resultados no ejecutados.
Separa cambios revisables por intención; no uses un commit de documentación para ocultar
una modificación de seguridad o un cambio de ancla editorial.

Conserva el historial existente y añade sign-off DCO en contribuciones nuevas según
[CONTRIBUTING.md](../../CONTRIBUTING.md). Antes de confirmar revisa diff, archivos nuevos y
exclusiones: evidencias revisadas y scripts reproducibles sí; perfiles, bases, claves y paquetes
runtime no. No se exige reescribir commits históricos para adaptar sus títulos a esta convención.
