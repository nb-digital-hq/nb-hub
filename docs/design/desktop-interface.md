# Interfaz de escritorio de NB Hub

> **Estado:** Aplicable.

Implementación: `apps/desktop`, con Tauri 2, Svelte 5 y TypeScript. Los colores siguen los roles
de Material 3 generados con Material Color Utilities ([decisión de paletas](../adr/ADR-007-material-you.md)).

## Carcasa

NB Hub comparte la carcasa de la suite con NB Sound, NB Books y NB SelfCare:

- **Barra lateral** con el logo estático de NB Hub, la navegación principal y, al pie, el botón
  **Contraer** y el de pantalla completa (también con `F11`). Contraída, queda un riel de iconos
  con nombres accesibles; la preferencia se conserva al reiniciar. Bajo 1080 px de ancho el riel
  se aplica solo.
- **Barra superior** con la búsqueda local de apps y acciones, el estado del servicio y el refresco.
  Los buscadores no muestran insignias de atajos; los atajos se explican solo en
  Ajustes → Controles.
- **Lienzo** redondeado y desplazable con el título de la vista y sus filtros. Bajo 816 px las
  acciones de la barra superior se compactan.

Los avisos operativos aparecen como un toast abajo a la derecha, con variantes y botón de cierre;
los avisos persistentes de configuración se quedan dentro de Ajustes.

## Vistas

- **Aplicaciones.** Un resumen con métricas del inventario real y el estado del servicio, y una
  ficha por app de la suite (NB Sound, NB Books, NB SelfCare, NB Capital, NB Vault y NB Memory) con
  su icono oficial. Cada ficha distingue si la app está instalada, detectada, disponible para
  instalar o aún no publicada, sin inventar versiones. Hay cuatro disposiciones (cuadrícula
  pequeña, mediana, grande y lista), filtro Todas/Instaladas y búsqueda; las tres se conservan al
  reiniciar. El menú de cada ficha permite abrir, elegir el ejecutable, instalar, actualizar o
  quitar la copia administrada, y conectar la app.
- **Conexiones.** El estado del servicio de este equipo, las apps conectadas y NB Mesh. Conectar
  una app abre su proceso, le pide la aprobación dentro de la propia app y, cuando el enlace se
  confirma, muestra aquí sus ajustes compartidos (por ejemplo, la frecuencia de copias). Cancelar
  no inicia la app ni concede permisos.
- **Recursos.** Modelos de IA compartidos, respaldos cifrados `.nbbackup` y los puertos NB Cloud y
  NB Turbo con sus estimaciones locales.
- **Ajustes.** General (vista de inicio y residencia en la bandeja), Apariencia, Privacidad,
  Controles y Acerca de. Las actualizaciones de NB Hub están dentro de **Acerca de**, como en el
  resto de la suite.

## Apariencia

- **Temas.** Los 100 temas de la suite en su orden canónico: NB Hub, NB Books, NB SelfCare,
  NB Sound, NB Capital, NB Vault y NB Memory, y al final los 30 estilos personales. Se eligen con
  muestras de sus paletas reales; la opción Sistema sigue el modo claro u oscuro del sistema.
- **Lenguajes de interfaz.** Material, Cupertino y Fluent cambian formas, bordes y barra lateral;
  los colores los pone el tema.
- **Escala** de 75 a 150 % con el zoom nativo del webview, **tipografías** locales con muestra,
  **idioma** (español, inglés y portugués), **contraste alto** y **movimiento reducido**. Todo se
  aplica al momento.

NB Hub nunca cambia la escala, la tipografía ni el tema de las otras apps. Las fuentes viajan con el
frontend junto con sus licencias; no hay fuentes ni imágenes remotas.

## Selectores

Escala, tipografía y disposición usan `MenuSelect`: un botón compacto con un menú flotante que
escapa del contenedor desplazable, de modo que no se recorta al pasar el ratón ni al enfocar.
Admite teclado, marca la opción elegida, se cierra con Escape (devolviendo el foco a su botón) o al
pulsar fuera, y se ajusta al espacio disponible.

## Instalaciones por usuario

Cuando hay un paquete compatible firmado, el menú de la app ofrece descargar e instalar, actualizar
o quitar la copia administrada. El diálogo explica tamaño, autoridad de actualización y
conservación de los datos. La descarga muestra progreso en MB y porcentaje (o estado
indeterminado si aún no hay total), admite pausa y reanudación y descarta un paquete dañado. La
instalación ocurre fuera del hilo de la ventana y se rechaza mientras la app esté en uso. Los
ejecutables externos elegidos por el usuario se conservan.

## Interacción y accesibilidad

Controles nativos con nombres accesibles, selección identificada, foco visible, enlace para saltar
al contenido y diálogos con título. La ventana predeterminada mide 1280 × 960 y la mínima
1000 × 760. Arrastrar y el menú contextual web están bloqueados fuera de los campos editables, la
selección de texto se limita al contenido y las barras de desplazamiento son uniformes. Las
observaciones del servicio se pausan con la ventana oculta, y un estado pendiente nunca sustituye a
uno confirmado más reciente.

## Iconos

Los SVG oficiales de cada app están en `apps/desktop/public/icons` y se muestran junto a su nombre
accesible. `apps/desktop/src-tauri/icons/mark.svg` es el original de NB Hub; los PNG de 32 a 512
píxeles, el ICO y el ICNS se generan desde él con `pnpm --dir apps/desktop tauri icon`.

## Comprobación

`pnpm --dir apps/desktop check:palettes` comprueba las paletas generadas. Los avisos de
dependencias viajan en `public/licenses`. La vista previa nativa (`pnpm build:preview`) integra el
frontend y se ejecuta junto a su servicio vecino.
