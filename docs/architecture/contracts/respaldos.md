# Respaldo ciego .nbbackup y Llave Soberana — contrato v1

> **Estado:** Aplicable.

Implementado en `nb-backup`, con flujo local por supervisor, CLI e interfaz. Cada app conserva
sus propias copias; NB Hub solo sincroniza su frecuencia y no presenta como suyo ningún
respaldo de NB Sound, NB Books o NB SelfCare.

## Llave y custodia

BIP-39 estándar, lista inglesa, 12 palabras (128 bits de entropía) o 24 (256 bits), checksum
validado y entropía del sistema operativo. BIP-39 deriva su seed de 64 bytes mediante
PBKDF2-HMAC-SHA512/2048, normalización estándar y passphrase vacía en v1. No se introduce
una contraseña extra implícita. Cada contenedor deriva una clave de 32 bytes mediante
HKDF-SHA256, salt aleatorio propio e info UTF-8 `NB Digital .nbbackup v1`.

La UI exige volver a escribir la frase antes de activar la llave. Tras confirmar elimina
la frase del DOM; revelarla requiere una acción explícita. No se persiste en preferencias,
archivos planos ni logs. Rust usa wrappers zeroize para frase, seed y clave derivada.
El frontend JavaScript borra referencias y controles; no promete borrado físico de memoria
administrada por el motor. Se puede bloquear la llave o conservarla opcionalmente en el
llavero del sistema, separado de Mesh, adhesión y distribución. Una custodia existente se
retira antes de configurar otra llave. La UI exige confirmar que se conserva la frase
fuera del equipo antes de borrar la custodia; avisa de que la necesitarás para recuperar. La ausencia del llavero falla explícitamente; nunca
produce un fallback a texto plano. Perder la frase y la custodia impide recuperar archivos.

Los comandos administrativos `backup_generate`, `backup_import`, `backup_confirm`,
`backup_reveal`, `backup_load`, `backup_lock`, `backup_forget`, `backup_create`,
`backup_verify` y `backup_restore` viajan por el canal privado del supervisor.
Secretos, comandos y respuestas tienen Debug redaccionado. La generación/revelado de frase
solo se entrega a la UI que los solicita; `nbctl infrastructure node` rechaza esas dos
operaciones para que no acaben en stdout. La CLI recibe una frase por stdin y nunca por argv.

Crear, verificar y restaurar devuelven `backup_started` con ID. `status.backup.job`
informa `running`, `completed` con manifiesto o `failed` con código fijo. Son trabajos
en workers cancelables: el bucle de red y el canal de control siguen disponibles.
El cierre del host cancela, espera al worker y retira salidas incompletas. El estado
del trabajo es de sesión; tras reiniciar se verifica explícitamente el archivo existente.

## Formato binario congelado

Todos los enteros del framing están en big endian. No hay campos de longitud variable
sin límite previo.

| Orden | Tamaño | Contenido |
| --- | --- | --- |
| Cabecera | 8 bytes | ASCII `NBBKUP01`, familia y versión 1 |
| Salt | 16 bytes | Aleatorio, usado por HKDF |
| Prefijo nonce | 16 bytes | Aleatorio |
| Bloque 0 | u32 + ciphertext | Manifiesto JSON cifrado, máximo 64 KiB antes del tag |
| Bloques 1…n | u32 + ciphertext | Exportación, bloques de 1 MiB salvo el último |
| Bloque n+1 | u32 + ciphertext | Marcador autenticado ASCII `END` |

AEAD XChaCha20-Poly1305 con tag de 16 bytes por bloque. Nonce de 24 bytes: prefijo aleatorio
de 16 y contador de 8. AAD: cabecera completa de 40 bytes + contador de 8 bytes.
No se reutiliza un contador dentro del archivo. Salt y prefijo se generan para cada archivo.
La cabecera no revela la app, sus nombres de archivo, contenido ni hashes; el tamaño total
sigue siendo observable. El manifiesto y la exportación están cifrados. No se comprime.

Manifiesto v1: `schema:1`, `app`, `export_version:1`, `kind` (`user_export`,
`sqlite_snapshot` o `sqlite_delta`), `base_sha256` (obligatorio solo para delta), `bytes`
y `sha256` del contenido plano. Los hashes usan 64 caracteres hexadecimales minúsculos.
La implementación acota entradas a 1 TiB y los buffers a bloques de 1 MiB; el límite de
archivo cifrado incluye su framing. Se rechazan campos desconocidos, versión inválida,
truncados, reordenamiento, bloques de tamaño incorrecto, bytes finales, AEAD inválido y
hash diferente. No se confirma un archivo por comprobar solo la cabecera.

Crear no sobrescribe destinos, usa permisos 0600 en Unix, detecta cambios en el origen
entre sus dos lecturas y elimina salidas fallidas. Verificar no requiere red ni llavero si
se proporciona la frase. Restaurar verifica el archivo completo antes de crear la salida,
y verifica nuevamente durante la escritura; nunca sobrescribe un archivo existente.
Una interrupción abrupta puede dejar una salida incompleta: no se acepta como verificada
ni se reanuda de forma implícita. La UI confirma únicamente cuando termina la operación.

## Puerto propietario y aislamiento

`nb-capability::infrastructure::BackupOwnerPort` conserva exportación y restauración en la
app. Esta genera un snapshot SQLite consistente con su API de respaldo; nunca entrega la
ruta de su base activa ni obliga al Hub a abrirla. Un delta requiere base hash exacta,
versión de exportación y reglas de aplicación definidas por el propietario.

`nb-protocol::infrastructure::BackupOwnerRequest/Reply` define el intercambio con el propietario:
exportar, obtener ticket temporal, leer bloques; iniciar restauración con revisión esperada,
escribir bloques, confirmar transacción o cancelar. Los tickets no son rutas. Cada petición
requiere autorización explícita de app, operación y dispositivo, además del canal autenticado.
Bloques base64 de hasta 16 KiB planos, offsets exactos y caducidad máxima de 120 segundos;
la app limita una restauración activa por ámbito y compara/aplica revisión en su transacción.
Son requisitos que debe cumplir el adaptador de una app para ofrecer estas operaciones; la
versión 1.0 no los anuncia en ninguna app.

NB Hub permite crear y restaurar una exportación elegida por el usuario bajo `nb.hub`
(`user_export`). Recuperar ese archivo no implica importar una base o confirmar la revisión
de Sound/Books/SelfCare. Ninguna app se marca «protegida» por guardar una solicitud en el hub.

Véase el [ADR-016](../../adr/ADR-016-recursos-locales-y-puertos.md).
