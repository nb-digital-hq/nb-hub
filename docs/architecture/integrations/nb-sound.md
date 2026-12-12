# Primera integración: NB Sound

> **Estado:** Aplicable.

Adaptador implementado según el ADR-013 y comprobado en Linux.

## Respaldo existente

| Comportamiento observado | Evidencia relativa a NB_Sound |
| --- | --- |
| Frecuencias permitidas: 0, 1, 7 y 30 días | `src-tauri/src/copia_seguridad.rs`: `FRECUENCIAS`, `fijar_frecuencia` |
| Estado: frecuencia, nombre de carpeta, última copia y restauración pendiente | Mismo módulo: `EstadoCopia`, `estado` |
| Guardado y consulta desde comandos Tauri | `src-tauri/src/comandos.rs`: `copia_frecuencia`, `copia_estado` |
| Selector nativo de archivos y carpeta en Rust | Mismo módulo: `copia_crear`, `copia_restaurar`, `copia_elegir_carpeta` |
| ZIP `.nbsound-backup`, SQLite mediante VACUUM INTO, manifiesto de integridad | `src-tauri/src/copia_seguridad.rs` |
| Restauración preparada para el siguiente arranque | Mismo módulo: `preparar_restauracion`; `src-tauri/src/lib.rs` |
| Comprobación automática tras 120 s y luego cada 6 horas mientras Sound vive | `src-tauri/src/lib.rs`, hilo `copia-automatica` |
| Retención de tres copias automáticas | `src-tauri/src/copia_seguridad.rs`: `GUARDADAS` |

El formato excluye audio, secretos del llavero e identidad del servidor móvil. No debe
presentarse como respaldo de toda la suite ni de todos los archivos de música.
Los intervalos en días no son una cita de calendario ni garantizan ejecutar con Sound cerrado.

## Adaptación implementada

`frecuencia_compartida.rs` de Sound implementa el propietario sobre sus preferencias.
V12 añade únicamente la secuencia de `copia_frecuencia`. Una transacción `BEGIN IMMEDIATE`
compara revisión y guarda preferencia/contador juntos. Las lecturas son coherentes y se
conserva la frecuencia heredada como JSON `1.0`. La identidad procede de la instalación
existente. La época cambia al iniciar la autoridad, después de restaurar si corresponde.

Los comandos Tauri y el enlace externo comparten una instancia. La interfaz envía su
revisión, trata conflictos, recibe `copia:frecuencia` y evita aplicar respuestas antiguas
sobre notificaciones más recientes. Ante respuesta perdida consulta, sin repetir la escritura.
Los bindings se generan con ts-rs. El motor y el planificador de copias siguen en Sound.

Las bibliotecas se incorporan mediante [exportación sellada](../shared-libraries.md), con
licencia y configuración de formato propias. Su verificador se ejecuta en los guardianes
de Sound sin depender de Hub. No se copió código GPL a Hub.

El [puerto explícito de desarrollo](../contracts/puerto-de-desarrollo.md) solo expone
`backup.frequency` versión mayor 1, recurso `schedule`. No se abre en el arranque
independiente. Cerrar el supervisor detiene el enlace y conserva Sound vivo.
El host ya registra y enruta esta capacidad mediante el consentimiento del escritorio.
La interfaz observa ese registro; véase el [contrato](../contracts/registro-local.md).

**Compatibilidad de esquema:** un binario anterior rechaza una base V12. La migración
conserva el respaldo previo V11; no se promete downgrade directo. No cambia el formato ZIP
ni el contrato móvil.

## Alcance de la primera capacidad

Consultar estado y cambiar exclusivamente la frecuencia admitida. Quedan fuera de esa primera
capacidad crear/restaurar copias, elegir rutas, reprogramar el hilo, ejecutar con Sound cerrado
y respaldar otras apps. Cada ampliación requiere su contrato y validación propios.

Esta delimitación permite comprobar el flujo completo con un ajuste real sin mover funciones
de Sound ni cambiar su formato de respaldo.

## Compatibilidad existente

Sound ya implementa HTTPS/WSS, QR, tokens persistentes, mDNS `_nbsound._tcp.local.` y
sincronización móvil. Referencias: `src-tauri/src/movil/` y
`docs/adr/decisions/ADR-005-contrato-movil.md`.

El contrato móvil actual se conserva. La primera integración local no requiere sustituir
emparejamientos, certificados ni endpoints. Mesh necesita un plan de coexistencia antes de
reemplazar cualquiera de esas piezas.

Toda ampliación sigue el contrato de trabajo y las decisiones de Sound.
