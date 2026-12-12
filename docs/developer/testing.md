# Verificación

> **Estado:** Aplicable.

```bash
node scripts/verify.mjs
RUSTDOCFLAGS="-D warnings" cargo doc --locked --no-deps --workspace
cargo run --locked -p nbctl -- ping
cargo run --locked -p nbctl -- capabilities
cargo run --locked -p nbctl -- host-check
```

La verificación integral cubre guardianes, formato, Clippy, pruebas, compilación, Svelte y
recursos. Rustdoc estricto no sustituye cobertura de documentación: el guardián de fuente
comprueba el contrato editorial de las APIs. Los [informes](../audit/README.md) registran
salidas reales y pruebas ignoradas, sin contar una definición de CI como ejecución.

Para UI usa el binario nativo con perfil propio y capturas originales WebKitGTK. No reemplaces
IPC por respuestas de fixture para afirmar integración. Elimina cuentas de llavero y procesos
propios al terminar; conserva solo la ventana útil sin inspector. Un loopback real no equivale
a teléfono físico ni valida un sistema operativo distinto.
