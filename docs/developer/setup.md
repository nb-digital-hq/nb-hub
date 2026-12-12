# Entorno de desarrollo

> **Estado:** Aplicable.

Requiere Rust 1.98 o posterior con rustfmt/Clippy, Node 22.18 o posterior, pnpm 11 y bibliotecas
nativas Tauri. Linux necesita GTK/WebKitGTK y un compilador C para los fixtures SQLite; no se
usan esas bases temporales como integración de una app real.

```bash
pnpm --dir apps/desktop install --frozen-lockfile
node scripts/verify.mjs
node scripts/build-preview.mjs
./scripts/open-preview.sh
```

La vista previa contiene frontend, servicio y CLI vecinos. Para recarga de desarrollo sigue
la [guía original](code-map.md); no confundas Vite con el paquete integrado. Conserva ambos
lockfiles Rust y el del frontend. No instales targets ajenos ni cambies herramientas del usuario
solo para afirmar soporte de una plataforma que no puede ejecutarse aquí.
