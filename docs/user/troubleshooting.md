# Diagnóstico de problemas

> **Estado:** Aplicable.

Si una ficha no abre, vuelve a comprobar su selección y revisión del inventario; no se sustituye
una ruta ausente silenciosamente. Si una capacidad falta, comprueba la app propietaria y sus
permisos, no su base de datos. Una app detectada puede carecer de adaptador compatible.

Ante hash o firma incorrectos, conserva el rechazo: no desactives la verificación. Para Mesh,
compara identidad y revocación antes de reconectar a otra dirección. Si el teléfono no llega al equipo,
comprueba que el cortafuegos deja entrar el puerto TCP 47830 desde la red local. Ante un .nbbackup alterado
o una llave incorrecta no se confirma restauración. Si falla el llavero, usa la frase propia sin
crear un fallback en texto plano. Adjunta versión/commit y pasos mínimos sin secretos a un
diagnóstico; vulnerabilidades siguen [SECURITY.md](../../SECURITY.md).
