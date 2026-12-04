# ADR-007: Material You como base visual de Hub

> **Estado:** Aceptado.
> Alcance y evidencia: se conservan las notas de implementación y plataforma del acta.

Fecha: 2026-11-11. Estado: adoptado por corrección editorial explícita.

## Contexto y decisión

La primera vista previa usó un estilo propio con colores fijos. Eso separó visualmente al
hub de Sound y Books, que comparten Material 3, Material Color Utilities y roles `--m3c-*`.
Se corrige esa decisión conservando la identidad del Hub dentro del mismo sistema.

- Paletas Tonal Spot calculadas con la misma versión de Material Color Utilities utilizada
  por las apps de referencia. Los componentes usan roles semánticos, sin colores literales.
- Superficies y contenedores tonales; navegación con indicador de selección; tarjetas y
  diálogos de forma extra grande; botones llenos/tonales y controles segmentados; estados
  de interacción y foco visibles, tipografía Inter distribuida localmente.
- Cinco semillas de color, modo del sistema/claro/oscuro y contraste alto real, recalculado
  mediante el nivel de contraste de Material. No se copia ni cambia el tema de otra app.
- Paleta de fábrica pregenerada para el primer fotograma. El cálculo de acentos personales
  se carga a demanda, y una elección nueva invalida un cálculo anterior pendiente.

Como Sound y Books, se usan elementos HTML nativos estilizados. Se conserva su semántica,
teclado y diálogos. No se depende de mixins CSS experimentales ni se modifica código de
esas apps. La biblioteca de color se consume directamente bajo Apache 2.0; Inter se
redistribuye sin modificar bajo OFL-1.1, con los avisos dentro de la aplicación.

## Validación y límites

Pruebas de migración de preferencias, configuración dañada, seguimiento del sistema,
contraste de los pares de texto en todos los acentos y aumento real del contraste alto.
Comprobar persistencia, cambio rápido de acentos, foco, temas, navegación y consentimiento
en el webview real. Revisar ambas apariencias antes de sustituir la ventana de revisión.

El cambio solo afecta al Hub. No cambia capacidades, contratos, permisos ni las bases
de las demás apps.

## Refinamiento después de revisar las vistas reales

La adopción de Material 3 no determina una composición promocional ni radios de 28 px
en todos los elementos. La revisión posterior de mantenimiento retira esa composición: fichas
de 16 px, lienzo de 24 px, diálogos de 28 px y contenido operativo. Ver el
[diseño vigente](../design/desktop-interface.md) y la validación.
Se conservan la biblioteca, los roles, las preferencias y el cálculo de paletas.
