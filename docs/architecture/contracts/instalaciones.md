# Instalaciones administradas por usuario

> **Estado:** Aplicable.

Implementado para Linux x86_64.
Decisión: [ADR-010](../../adr/ADR-010-instalaciones-por-usuario.md).

## Alcance y autoridad

`InstallationStore` pertenece al consumidor de distribución, separado del host IPC. Su
raíz es privada y distinta del cache de descargas y de los datos de las apps. La UI usa
sus directorios propios de datos/cache; el CLI requiere indicar las raíces explícitamente.
Solo se admite un artefacto revisado que declare su contrato administrado, en el SO y
arquitectura actuales: `sound_linux_v1` (Sound 1.0.0 o posterior) o `books_linux_v1` (Books
1.0.0 o posterior). No se habilita ninguno en paquetes anteriores. Cada aplicación vive en
su propia carpeta del almacén, con su diario y su registro: instalar una no toca la otra.

| Contrato | Raíz del `.tar.gz` | Ejecutables admitidos | Requeridos además |
| --- | --- | --- | --- |
| `sound_linux_v1` | `usr` | `bin/nb-sound`, `bin/fpcalc` | ONNX Runtime, licencias, entrada de escritorio |
| `books_linux_v1` | `nb-books-<versión>-linux-x86_64` | `bin/nb-books`, `bin/nb-books-avx2` | `LICENSE`, `NOTICE`, avisos de terceros, entrada de escritorio |

La marca se escribe en `<raíz>/bin/.nb-hub-managed`. Ver [Books](../integrations/nb-books.md).

No se solicita elevación ni se sustituye una instalación externa. Sound conserva datos,
preferencias, copias, migraciones y dominio. La marca pública de instalación determina
que Hub es la autoridad de sus binarios; el actualizador independiente de Sound
rechaza esa copia antes de usar la red. Una instalación externa conserva su actualizador.

## Estructura y estados

Dentro de la raíz hay una carpeta `nb.sound`, con `operation.lock`, `running.lock`,
`active.json`, un diario temporal `operation.json` y versiones nombradas por SHA-256.
Cada versión conserva el paquete firmado, su `usr` extraído y la marca junto al binario.
No hay bases de datos ni bibliotecas personales dentro de ese árbol.

El registro contiene esquema 1, ID del artefacto y SHA-256. Se resuelve únicamente contra
metadatos revisados del índice incluido o pruebas históricas del catálogo firmado.
Un recibo deserializado no otorga confianza. El catálogo compuesto conserva los artefactos
requeridos por el registro activo y el diario, aunque su oferta haya caducado.

| Estado | Evidencia |
| --- | --- |
| `absent` | No existe un registro activo |
| `installed` | Paquete conservado verificado y árbol extraído comparado íntegramente |
| `corrupt` | El registro es reconocible, pero bytes, marca, permisos o árbol no coinciden |

Un registro/diario irreconocible produce `INSTALLATION_RECORD_INVALID`, sin adivinar ni
borrar un árbol. `registered_executable` comprueba presencia para listados, no integridad.
`executable` verifica de nuevo el paquete y el árbol antes de abrir una copia administrada.
La UI comprueba el estado íntegro al cargar, recuperar foco y terminar operaciones; no
relee cientos de megabytes en cada sondeo de salud. La apertura siempre vuelve a verificar.
Las consultas propias se serializan fuera del hilo de la ventana. El progreso de un trabajo
no inicia verificaciones completas; conserva el último estado confirmado hasta que termine.
El frontend mantiene una consulta en curso y agrupa las solicitudes pendientes para evitar
acumular verificaciones y descartar todas sus respuestas cuando el disco tarda más que el sondeo.

## Extracción y transacción

Las operaciones se serializan con bloqueo del SO. Sound mantiene un bloqueo compartido
sobre `running.lock`; el gestor necesita el exclusivo para instalar, actualizar o quitar.
El archivo permanece incluso sin instalación para evitar dos bloqueos sobre inodos distintos.

El paquete se copia a staging privado y se comprueba sobre el descriptor que se extraerá.
Se aceptan archivos regulares/directorios dentro de `usr`, sin rutas absolutas, `..`,
duplicados, enlaces, dispositivos, FIFO ni permisos heredados del archivo. Límites: 4096
entradas de archivo, 8191 nodos de árbol incluidos directorios implícitos, profundidad 24,
256 MiB por entrada y 512 MiB expandidos. Se requieren binarios,
ONNX Runtime, licencias y entrada de escritorio. El árbol no admite archivos adicionales.
Las cabeceras PAX/GNU se rechazan mediante iteración sin procesamiento previo para no
acumular metadatos fuera de esos límites. El contrato v1 acepta únicamente los dos
ejecutables conocidos (`nb-sound` y `fpcalc`); otro binario requiere revisar el contrato.

El diario se sincroniza antes de staging. Se sincronizan archivos/directorios; después se
publica la versión por rename y se cambia `active.json` mediante reemplazo atómico. Ese
registro es el commit. Antes de él, recuperar conserva la versión previa y descarta la
nueva; después, conserva la nueva y termina de retirar los binarios anteriores.
Si la versión confirmada ya está en uso tras una caída, se permite verificarla y se
aplaza la limpieza hasta que libere su bloqueo; no se mutan sus archivos mientras corre.

Una actualización exige SemVer estrictamente mayor; no se cambia de versión mediante
rollback automático. El mismo hash válido es idempotente. Una copia corrupta se quita
explícitamente antes de reinstalar. Desinstalar retira el registro y sus binarios, con el
mismo diario, sin tocar datos ni instalaciones externas. La recuperación no ejecuta apps.

## Consumidores y consentimiento

La UI ofrece descarga/instalación solo cuando hay contrato compatible en su catálogo.
Pide confirmación, muestra progreso, permite pausar la descarga y confirma instalación
solo tras commit y verificación. El 100 % de bytes todavía significa verificación pendiente.
Quitar requiere confirmación separada. La selección de otra instalación sigue disponible.

La confirmación fija el ID de la versión mostrada: preparar e instalar resuelven ese mismo
artefacto autenticado, incluso si cambia la oferta. La intención de descarga persiste ID y
SHA-256 en el cache privado; tras reiniciar se puede continuar el paquete aprobado. Una
referencia inválida no selecciona silenciosamente otra versión: se informa del error y se
ofrece descartar la preparación, sin borrar catálogos, instalaciones ni datos de Sound.

Comandos del CLI: `nbctl installations status <raíz>`, `install <artefacto> <cache> <raíz>`
y `uninstall <raíz>`. No acceden a red; instalar requiere preparar antes el paquete con
`nbctl packages`. No reciben comandos de shell ni rutas internas de apps propietarias.
`--metadata-root <directorio>` incorpora evidencia remota autenticada en los comandos de
paquetes e instalaciones; sin esa opción, el CLI conserva el índice incorporado.

Si una copia administrada seleccionada deja de estar disponible, no se inicia
automáticamente una instalación personal anterior: el usuario debe seleccionarla.
En Linux se rechaza abrir simultáneamente otra copia de Sound, de forma conservadora,
sin usar el nombre del proceso como prueba de identidad ni concederle permisos.

## Límites de plataforma y verificación

El tar depende de GTK/WebKitGTK y bibliotecas de sistema. Ejecutarlo en este Linux no
acredita una máquina limpia. Los paquetes deb/rpm, AppImage, Windows y macOS los instala el
sistema operativo; NB Hub no los administra.
