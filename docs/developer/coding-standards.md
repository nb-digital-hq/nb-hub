# Normas de código y documentación

> **Estado:** Aplicable.

La documentación interna y los comentarios están en español; comunidad de raíz en inglés.
No se usan emojis ni TODOs sin contexto y fecha/issue. Los comentarios explican invariantes,
por qué se elige una alternativa y límites reales, no describen sintaxis evidente.

Rust documenta módulos principales con `//!` y cada función, struct, enum y trait `pub` con
`///`. Las operaciones que retornan Result incluyen `# Errors`; las invariantes con panic se
explican en `# Panics`. Los ejemplos complejos se ejecutan como doctests. No se ocultan fallos
de validación tras unwrap ni se imprimen entradas privadas. Mantén rustfmt y Clippy sin advertencias.

TypeScript documenta tipos, interfaces, constantes y funciones exportadas con JSDoc/TSDoc.
Svelte incluye un bloque `@component` con propósito y props; sus acciones delegan al puente.
Los secretos no van a consola ni almacenamiento web. El catálogo SVG es cerrado y estático:
`{@html}` solo se admite para sus geometrías revisadas, nunca para contenido de entrada.

Los guardianes detectan ausencia documental, enlaces rotos, estados, duplicados y truncados.
No sustituyen revisar la exactitud del texto. No generes páginas repetidas para llenar un árbol:
la referencia de API sale de Rustdoc y el resto conserva una fuente propietaria por hecho.
[Constitución](../architecture/constitution.md) y [pruebas](testing.md).
