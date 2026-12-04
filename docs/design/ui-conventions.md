# Convenciones de interfaz

> **Estado:** Implementado.

Carcasa fija con lateral, barra superior y lienzo redondeado como único scroll principal.
Buscador en píldora a la izquierda, estado y CTA principal a la derecha; se compactan en estrecho.
El h1 y filtros pertenecen al lienzo. Colapsar el lateral no cambia el índice de Ajustes.

Colores de temas_suite.json prevalecen sobre roles principales; Material Color Utilities deriva
solo faltantes. Los controles y tarjetas usan --m3c-*. Selectores/contextuales usan portal y
posición en viewport. Progreso y errores viven en la tarjeta correspondiente; avisos transitorios
usan el toast inferior derecho. No se imprimen atajos fuera de su categoría de Ajustes.

El [catálogo SVG](icons.md) y la [interfaz de escritorio](desktop-interface.md) completan estas reglas.
