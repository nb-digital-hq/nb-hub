# ADR-006: registro privado de propietarios y primer escritorio

> **Estado:** Aceptado.
> Alcance y evidencia: se conservan las notas de implementación y plataforma del acta.

Fecha: 2026-11-11. Estado: adoptado dentro de la continuación autorizada por NB Digital.

## Decisión

El supervisor de escritorio inicia el host local mediante tuberías privadas. Registra un
propietario solo tras iniciar explícitamente su binario y comprobar PID, credencial y clave
de recurso. El host verifica de nuevo ese enlace y exige permisos distintos de lectura,
escritura y observación para la clave completa, incluida la instalación. Solo el canal
administrativo privado registra o retira propietarios. No se admite autorregistro por nombre.

Los comandos del host se añaden al contrato interno v1. Catálogo y permisos se evalúan por
sesión. La app sigue siendo propietaria del dominio. Una pérdida de respuesta exige lectura
posterior; no se reenvían escrituras. Revocar impide nuevos despachos y nuevas respuestas;
una escritura ya autorizada y ejecutándose puede haber confirmado y debe reconciliarse.

La primera UI usa Tauri 2, Svelte 5 y TypeScript. Solo Sound y Books tienen soporte PC
confirmado. La UI enumera esas dos apps; detecta binarios y permite abrirlos. Un binario
elegido explícitamente se guarda como configuración del Hub, nunca como dato de la app.
Conectar Sound solicita consentimiento visible para leer/cambiar su frecuencia de respaldo.
NB Books y NB SelfCare se conectan del mismo modo con sus propias capacidades.

El registro comprueba vínculo de proceso/canal, no firma editorial del ejecutable. La
autenticidad de distribución la aportan el catálogo firmado y el gestor verificado de ADR-010 y
ADR-011.
La selección de archivo usa un diálogo nativo; no se ejecutan cadenas de shell.

La interfaz no muestra botones que simulen operaciones sin implementación. El cierre del hub cierra host y enlaces, pero conserva
las aplicaciones independientes. Los hijos de prueba sí se terminan y sus datos se limpian.

## Publicación y limpieza

NB Digital autoriza publicar la release correspondiente cuando Sound o Books se modifican.
Sound incorpora la nueva capacidad opcional en 2.1.0; se verificará y publicará mediante su
workflow existente de instaladores firmados. Books no se modifica para abrirlo desde el hub.
No se actualiza automáticamente una instalación personal durante la prueba.

Tras verificar, retirar directorios temporales, copias de bundles para revisión, toolchains
temporales y compilaciones de pruebas prescindibles. Conservar solo el entorno necesario
para la UI abierta y el desarrollo local normal; no borrar datos personales ni artefactos
preexistentes sin evidencia de que los creó este trabajo.
