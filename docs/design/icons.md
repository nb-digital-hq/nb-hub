# Catálogo maestro de iconos SVG

> **Estado:** Implementado.

El catálogo maestro reúne geometrías Apache-2.0 de NB Sound, NB Books y controles comunes revisados. Rejilla
viewBox 0 0 24 24, área segura 2–22, fill none, stroke currentColor, grosor 1.5 y extremos/uniones
round. No admite colores, scripts, texto, recursos externos ni SVG remoto.

Hub conserva copias exactas en src/iconos.ts y src/SuiteIcon.svelte. Su Icon.svelte es
solo un adaptador de nombres heredados: no declara paths propios. Los siete SVG de public/icons
siguen siendo logos oficiales y no forman parte del catálogo de controles.

El manifiesto distribution/suite-icons.json fija procedencia y hashes. El guardián verifica
geometría estática, alias y copias; la comparación con el maestro local es adicional y no una
dependencia de CI. Cambiar el maestro exige revisar semántica, sincronizar, comprobar hashes y
validar en WebKitGTK. `scripts/check-suite-icons.mjs` lo comprueba en cada verificación.
