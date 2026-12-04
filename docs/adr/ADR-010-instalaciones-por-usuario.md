# ADR-010: instalaciones por usuario con una sola autoridad de actualización

> **Estado:** Aceptado.
> Alcance y evidencia: se conservan las notas de implementación y plataforma del acta.

Fecha: 2026-11-12. Estado: en implementación y validación; no es soporte multiplataforma.

## Evidencia y decisión

El tar Linux firmado de Sound contiene nueve archivos regulares, sin enlaces: binarios,
ONNX Runtime, licencias, iconos y entrada de escritorio. No es autocontenido respecto a
WebKitGTK/GTK del sistema. Sound resuelve `fpcalc` junto a su ejecutable; la biblioteca
ONNX necesita resolución relativa explícita para una instalación por usuario.

El primer formato administrado será ese tar Linux x86_64, únicamente cuando sus metadatos
revisados declaren el contrato `sound_linux_v1`. No se habilita Sound 2.1.1, que no lo
implementa. Un paquete firmado no demuestra por sí solo compatibilidad con el contrato.

El almacén privado tiene `nb.sound/<sha256>/usr/...`, paquete firmado conservado, registro
activo y diario durable. El gestor modifica únicamente este árbol. No sustituye ejecutables
en `/usr`, no importa instalaciones personales ni abre datos/configuración de Sound.
Las descargas y las instalaciones usan raíces diferentes.

La marca `.nb-hub-managed` junto al ejecutable contiene exactamente
`nb-hub-managed-v1` seguido de LF. Sound comprueba marca y estructura, resuelve sus
recursos dentro de la misma versión y mantiene un bloqueo compartido sobre `running.lock`
en la carpeta de la aplicación. El gestor requiere bloqueo exclusivo para instalar,
actualizar o quitar. Ese archivo nunca se elimina. La marca es metadato público de la
instalación, no credencial ni prueba de firma.

Sound rechaza su actualizador propio antes de salir a red con `INSTALLATION_MANAGED` y
explica que la actualización corresponde a Hub. Fuera de este árbol no cambia su
actualizador. La aceptación del contrato necesita nueva release y prueba del paquete real.

## Transacción y recuperación

El contenido se copia y verifica sobre el descriptor privado que se extraerá. La extracción
acepta solo directorios y archivos regulares dentro de `usr`, rechaza rutas inseguras,
duplicados, enlaces y entradas especiales; limita cantidad, profundidad y bytes expandidos.
No aplica propietarios, atributos ni permisos privilegiados del archivo.

Antes de escribir se sincroniza el diario. Una versión completa se publica con rename;
el registro activo se reemplaza atómicamente después de sincronizar archivos/directorios.
Recuperar antes de ese commit conserva la versión anterior y descarta staging; recuperar
después conserva la nueva y termina la limpieza. Desinstalar retira primero el registro
y después únicamente sus binarios, conservando datos y el bloqueo estable.

El estado instalado verifica el paquete conservado y compara sus bytes con los archivos
extraídos; un recibo local no autentica el contenido. Se rechazan downgrades, incluso si
el paquete anterior sigue firmado: un cambio de binarios no revierte migraciones de datos.
Un índice nuevo debe conservar los metadatos necesarios para verificar versiones instaladas.

## Alternativas y límites

- Extraer directamente sobre `/usr` requiere elevación y recuperación de archivos globales:
  diferido a un backend de plataforma con sus pruebas.
- Usar AppImage sin coordinar su actualizador deja dos autoridades: rechazado.
- Prometer que el tar resuelve dependencias de cualquier Linux: rechazado; el recorrido
  nativo debe comprobar el paquete en este entorno y no acredita una máquina limpia.
- Recuperar automáticamente una versión antigua después de migrar datos: rechazado.

Deb/rpm, Windows y macOS siguen requiriendo delegación y ejecución nativa. No se instalan
formatos desconocidos ni se presentan como disponibles los paquetes inexistentes de Books.
