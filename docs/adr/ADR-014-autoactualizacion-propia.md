# ADR-014: actualización propia mediante instaladores nativos

> **Estado:** Aceptado.
> Alcance y evidencia: se conservan las notas de implementación y plataforma del acta.

Fecha: 2026-11-14. Estado: aceptado e implementado.

## Contexto

Se indicó que Hub se actualice a sí mismo. ADR-012 ya fija clave independiente,
paquetes con servicio vecino, repositorio privado y verificación editorial. La instalación
propia requiere detener esos componentes sin trasladar responsabilidades a Sound o Books.

## Decisión

Usar Tauri Updater 2.14.1 para la instalación y recuperación nativas, conservando la clave
existente, firmas ligadas a versión y prohibición de downgrade. La consulta, descarga y
lectura local se acotan en el escritorio. El host no adquiere HTTP ni custodia editorial.

La operación es explícita: comprobar, preparar/verificar y confirmar instalación/reinicio.
Los tres comandos rechazan ausencia de consentimiento. Los paquetes privados se pueden
seleccionar desde un catálogo local descargado por el usuario; no se incorporan tokens de
GitHub ni se cambia la visibilidad para habilitar el acceso en línea.

El gestor conserva exclusión de instalaciones durante el reemplazo. El runtime revoca su
sesión temporal con Sound y espera al cierre del host real; mantiene su lock hasta el
reinicio para impedir que el mantenimiento reabra el binario que se va a reemplazar.

La aplicación registra primero el plugin de instancia única; una segunda apertura
activa la ventana existente, sin crear otro host normal.

Solo se actualizan formatos reconocidos por su instalador. El tar que deriva del deb
lleva una marca portátil, y una AppImage extraída sin su archivo original no se reemplaza
como AppImage. El catálogo se genera después de verificar todos los paquetes editoriales.

## Alternativas

- Reemplazador propio de ejecutables: exige resolver permisos, archivos abiertos y
  recuperación para cada plataforma, duplicando una responsabilidad del instalador.
- Solo abrir la página de descargas: sirve como acceso manual, pero no satisface la
  actualización gestionada desde Hub ni asegura qué bytes se ejecutan.
- Nueva clave o descargas sin firma para habilitar una demo: contradicen la autoridad
  acordada. Se conserva el anclaje y se informa de la ausencia de publicación comprobada.

## Consecuencias y comprobación

El motor es independiente de las capacidades de otras aplicaciones. La preparación
verificada se conserva en memoria; al cerrar se puede volver a seleccionar o descargar.
No se promete reanudación de esta descarga ni publicación accesible sin autenticar un
repositorio privado. La firma editorial no sustituye la firma de código de cada SO.

[Contrato](../architecture/contracts/autoactualizacion-hub.md) y
evidencia separan verificación local del recorrido de
instalación publicado. Fuente técnica: https://v2.tauri.app/plugin/updater/ y la API
instalada de `tauri-plugin-updater` 2.14.1.
