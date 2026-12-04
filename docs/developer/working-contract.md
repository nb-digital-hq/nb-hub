# Contrato de trabajo de NB Hub

> **Estado:** Aplicable.

Aplicar las instrucciones del usuario y trabajar en español neutro, con cambios pequeños,
verificables y consistentes con el sistema existente.

Antes de implementar, leer `README.md`, `docs/arquitectura.md`, el contrato afectado y el
paso correspondiente de `docs/plan.md`. Consultar la evidencia de la aplicación integrada.

## Reglas

- La lógica de dominio permanece en la aplicación propietaria. Integrar mediante consulta,
  comandos y notificaciones; no trasladar motores, respaldos ni bases al hub.
- No acceder directamente a bases privadas ni archivos de configuración de otras apps.
- No inventar capacidades para aplicaciones futuras. Una capacidad ausente se declara
  ausente; no se presenta como operativa ni se emula con datos reales supuestos.
- Diferenciar en la documentación: comprobado, requisito de diseño e implementado.
- Un adaptador puede ser necesario dentro de una app para exponer su lógica existente.
  Antes de tocar otro proyecto, leer sus reglas, evaluar el impacto y mantener sus contratos.
- No copiar código entre proyectos sin comprobar su licencia y las de sus dependencias.
- `nb-capability` se ejecuta en el propietario. Ningún ensayo se registra como app real.
  Una escritura debe comparar y persistir dato/revisión en la misma transacción del
  adaptador. Una prueba con SQLite temporal no cierra la integración de Sound.
- El estado mostrado como confirmado procede de la app propietaria. Nunca confirmar un
  cambio solo porque el hub lo guardó o envió.
- No registrar secretos, contenido privado ni rutas personales. Las capacidades requieren
  autorización por aplicación, dispositivo y operación, según corresponda.
- Cada cambio de comportamiento actualiza su documentación y recibe validación proporcional.
  Informar qué se comprobó y qué sigue sin comprobarse.

## Verificación

Ejecutar `node scripts/verify.mjs` tras cambios del servicio o sus contratos. Incluye
documentación, formato, Clippy, pruebas y compilación con `Cargo.lock`.
Para comprobar el consumidor real, ejecutar después `cargo run --locked -p nbctl -- ping`
y `cargo run --locked -p nbctl -- capabilities`.
Ejecutar `cargo run --locked -p nbctl -- host-check` tras cambios del host,
credenciales, permisos o ciclo de vida. Nunca imprimir sus credenciales para depurar.
La implementación Windows es experimental hasta completar su ejecución nativa; comprobar
además sus targets de código/pruebas cuando haya toolchain disponible. Una comprobación
cruzada de tipos no sustituye pruebas de named pipes, SID y DACL en Windows.

No documentar comandos o plataformas como comprobados hasta ejecutarlos. El workflow de
tres sistemas operativos es una definición de CI; los resultados deben registrarse aparte.
Mantener la documentación al día con el código en el mismo cambio.

## Alcance y continuación autorizados por mantenimiento (2026-11-11)

- Solo NB Sound y NB Books tienen soporte PC confirmado. Las otras apps no se presentan
  como portadas al escritorio ni se anuncian capacidades que todavía no existen.
- Continuar por hitos completos, sin detenerse por decisiones rutinarias. Antes de ofrecer
  una revisión visual, pulir y validar la UI y dejar su ventana nativa abierta.
- Si se modifica Sound o Books, ejecutar sus verificaciones y publicar la release
  correspondiente: NB Digital lo autorizó expresamente para este trabajo. Una regla local de
  aprobación no exige volver a pedir esa autorización. No publicar candidatos fallidos.
- Limpiar los resultados, procesos y entornos temporales creados por estas pruebas. Conservar
  solo la vista previa útil y sus componentes. No borrar datos personales ni cachés ajenas.
- Documentar qué funciona realmente, incluidos los límites de plataforma.

## Sistema visual

Material You / Material 3 es la base compartida con Sound y Books, según la corrección
editorial. Mantener roles semánticos `--m3c-*`, paletas calculadas, formas y jerarquía tipográfica
coherentes. Una identidad propia no autoriza sustituir ese sistema por colores y controles
definidos de forma independiente. Ver ADR-007 y docs/design/desktop-interface.md.
