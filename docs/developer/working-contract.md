# Contrato de trabajo de NB Hub

> **Estado:** Aplicable.

Los cambios son pequeños, verificables y consistentes con el sistema existente. La
documentación se escribe en español neutro.

Antes de implementar, leer `README.md`, `docs/architecture/README.md` y el contrato afectado
en `docs/architecture/contracts/`.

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

## Alcance

- NB Sound, NB Books y NB SelfCare son las apps de escritorio integradas. No se anuncian
  capacidades que una app todavía no expone.
- Antes de pedir una revisión visual, pulir y validar la UI en su ventana nativa.
- Si un cambio toca NB Sound, NB Books o NB SelfCare, ejecutar también sus verificaciones. No
  publicar candidatos fallidos.
- Limpiar los resultados, procesos y entornos temporales creados por las pruebas. No borrar
  datos de usuario ni cachés ajenas.
- Documentar qué funciona realmente, incluidos los límites de plataforma.

## Sistema visual

Material 3 es la base técnica compartida con NB Sound, NB Books y NB SelfCare. Mantener roles semánticos `--m3c-*`, paletas calculadas, formas y jerarquía tipográfica
coherentes. Una identidad propia no autoriza sustituir ese sistema por colores y controles
definidos de forma independiente. Ver ADR-007 y docs/design/desktop-interface.md.
