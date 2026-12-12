# ADR-011: catálogos firmados por su aplicación propietaria

> **Estado:** Aceptado.
> Alcance y evidencia: se conservan las notas de implementación y plataforma del acta.

Fecha: 2026-11-12. Estado: aceptado e implementado; comprobado en Linux.

## Contexto y decisión

El índice incorporado permite instalar Sound 2.1.3, pero cada actualización exige distribuir
otro Hub. `latest.json` de Tauri no autentica todos sus campos. Se añade un catálogo
firmado por aplicación, conservando la clave pública de Sound ya revisada. Esa clave solo
autoriza `nb.sound` y su repositorio conocido; no obtiene autoridad sobre Books o Hub.
No se incorporan claves recibidas de la red. Rotar una clave requiere actualizar los
anclajes del Hub por un canal aceptado; no habrá rotación automática en este formato.

Sound publicará `hub-catalog.json` y su firma Tauri/minisign como artefactos de su
release. Un productor de desarrollo verifica primero los siete paquetes reales contra
la clave pública de su configuración. No inicia la app, lee datos ni modifica su runtime.
La firma usa el secreto editorial que ya existe en CI; no se exporta al Hub.

El consumidor verifica los bytes antes de deserializar. Rechaza propietario/repositorio
ajenos, claves diferentes, metadatos incompatibles y un contrato administrado anterior a
su implementación. Emisión/caducidad, versión e inventario quedan dentro de la firma.
Las comprobaciones exactas se fijan en el contrato de distribución.

## Frescura, recuperación e instalaciones existentes

La consulta de red será explícita desde la UI/CLI. Abrir Hub carga solo evidencia
local. Se conserva un máximo monotónico de emisión y versión por propietario: no se
acepta un catálogo anterior ni dos cuerpos diferentes con la misma emisión. La misma
versión puede renovar su caducidad conservando los artefactos inmutables.

La persistencia privada conserva cuerpos firmados y un índice atómico. Publica primero
los cuerpos completos y sincronizados y después el índice, que es el commit. Un fallo no
reinicia la protección contra rollback ni vuelve silenciosamente al índice incorporado.
Los catálogos históricos conservan la prueba de artefactos instalados; su caducidad impide
ofrecerlos como novedad, pero no invalida sus bytes ni impide comprobar/abrir una instalación.
Los límites de almacenamiento son explícitos y se rechaza una ampliación que los exceda.

El consumidor compone el catálogo incorporado, el vigente y las pruebas históricas que
necesitan sus registros activos o de recuperación. Deserializar un índice local no concede
confianza: cada cuerpo referenciado vuelve a comprobar su hash y firma. Solo la verificación
marca un artefacto como revisado; solo una fuente vigente lo habilita como oferta.

## Alternativas y límites

- Confiar únicamente en HTTPS o `latest.json`: no autentica íntegramente los metadatos.
- Una clave de Sound para toda la suite: permite ampliar autoridad indebidamente; rechazado.
- Compartir o crear secretos en las apps consumidoras: innecesario y rechazado.
- Descargar al abrir la ventana: contradice el arranque sin red; rechazado.
- Borrar pruebas antiguas al caducar: impediría comprobar instalaciones válidas; rechazado.

La protección local presupone reloj razonable y conservación de su estado privado; no
protege frente a un proceso malicioso del mismo usuario ni revierte migraciones de datos.
La distribución y firma del propio NB Hub son otra frontera, decidida en ADR-012.
