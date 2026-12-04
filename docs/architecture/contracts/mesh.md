# NB Mesh: contrato

> **Estado:** Aplicable.

Implementado y comprobado en Linux; en Windows y macOS lo cubre la CI nativa. [Decisión y amenazas](../../adr/ADR-015-mesh-minimo.md).

## Componentes y autoridad

`nb-mesh` posee identidad y confianza de dispositivos; no depende de `nb-identity` ni de
`nb-distribution`. `nb-service` integra el dominio y supervisa sus tareas. Tauri/`nbctl`
utilizan el canal administrativo heredado. Las apps aisladas solo consultan presencia
mediante sesiones privadas con credenciales distintas y permisos explícitos por par.
La red permanece desactivada hasta una orden de inicio explícita.

## Plano de control

`ConfigureMesh` selecciona el almacén propio del supervisor. `Mesh` recibe un comando
etiquetado `op`: status, start, stop, create_invitation, cancel_invitation, join, confirm,
reconnect o revoke. Los comandos de confianza solo existen en el canal administrativo;
no se añaden al socket local público de consumidores. `MeshPresence` es solo lectura,
requiere concesión para el ID solicitado y revisa también revocación y ámbito del par.

Start recibe IP local concreta, puerto (0 permite uno libre; el escritorio pide el fijo 47830,
`PREFERRED_PORT`, y si está ocupado se usa uno libre), etiqueta, elección de mDNS
y modo de identidad. El modo normal usa el llavero nativo. El modo temporal es explícito,
solo en memoria y mantiene la identidad al detener/reabrir la red dentro del mismo proceso,
pero no entre procesos. No se usa automáticamente.

La invitación contiene versión, ID, dirección IP:puerto, huella pública, secreto aleatorio
y caducidad. Se codifica en `nbmesh:v1:` seguido de JSON en base64url sin padding. El QR
es SVG construido por el encoder local, en negro/blanco y con margen de lectura. La misma
URI se admite manualmente y funciona sin mDNS. El código de seis cifras se muestra después
del intento y debe compararse en ambas ventanas antes de confirmar.

El estado informa red activa, identidad pública, modo temporal, dirección real del listener,
descubrimiento activo, pistas no autenticadas, intentos pendientes y pares con ámbitos,
última actividad, conexión confirmada y revocación. No hay dispositivos de demostración.
El QR/URI se devuelven solo al crear la invitación; los estados generales no repiten el secreto.

## Transporte y permisos

ALPN `nb-mesh/1`, TLS 1.3 con prueba de posesión Ed25519 y pin de clave pública. Frames JSON
con longitud u32 big endian, máximo 4096 bytes, mensajes estrictos y plazos. Join consume la
invitación y obtiene un ID de intento ligado al exporter de TLS. Ambos lados aprueban una
intersección de ámbitos antes del commit y la confirmación final de sesión.

El único ámbito implementado es `{app:"nb.hub",capability:"mesh.presence"}`. Confiar en
el dispositivo y conceder ese ámbito son decisiones diferentes. No se autorizan datos ni
comandos de Books, Sound, SelfCare o otras apps. Las claves privadas no salen del host.

Resume exige que la clave ya esté autorizada y no revocada. La dirección de respuesta se
compone de la IP observada en el socket y el puerto anunciado por el par autenticado; no
se utiliza un host arbitrario proporcionado por un cliente no autenticado. Un cambio de
clave aborta la conexión. Las pistas mDNS no modifican la confianza. Reconectar puede usar una nueva dirección
manual o una pista del mismo ID; sigue exigiendo la clave previamente autorizada. Un cambio
de IP/puerto no permite sustituir esa clave.

## Vida y privacidad

Invitaciones de 1–120 s; UI usa 120 s. Se comprueban plazo monotónico y reloj civil para no
prolongarlas por suspensión o retraso del reloj. Solo un intento consume una invitación;
cinco códigos incorrectos la cancelan. La confirmación rechazada no puede reaprovecharse.
El heartbeat de sesiones existentes es acotado y no escribe disco en reposo.

La revocación se guarda en el registro propio antes de confirmar, elimina ámbitos y corta
la conexión. Su lápida bloquea futuras reconexiones del mismo ID incluso con otra invitación.
Stop/cierre del host elimina sesiones y descubrimiento, preservando la confianza pública.
Las apps propietarias conservan su uso offline. No se habilita red por abrir Conexiones.

## Alcance

La versión 1.0 conecta nodos de escritorio y comparte presencia. No incluye un cliente móvil
de NB Mesh ni operaciones de dominio de las apps.


## Límites operativos y CLI

NB Mesh admite IP locales IPv4 concretas (loopback, privadas o link-local). No abre un listener
en todas las interfaces ni conecta a direcciones públicas de Internet. La interfaz muestra
las direcciones realmente presentes; 127.0.0.1 permite comprobar manualmente el canal sin
mDNS. IPv6 no está admitido.

Se admiten 16 conexiones simultáneas, 8 intentos pendientes y 96 registros de pares,
incluidas lápidas. Antes de TLS se limitan 20 conexiones por IP/minuto y 64 globales/minuto.
Las pistas mDNS se acotan a 128 servicios y 24 IDs únicos en el estado de control. No son
pares autorizados ni prueba de que un dispositivo esté en línea. Las sesiones usan una
sonda autenticada cada 10 s, con plazos de lectura/escritura y comprobación de actividad
para descartar canales obsoletos tras suspensión. No hay reconexión automática indiscriminada.

La cancelación puede retirar una aprobación todavía pendiente de completar el vínculo.
El commit y la admisión de sesión vuelven a comprobar esa aprobación bajo el mismo mutex;
no se conserva una autorización nueva por una respuesta tardía. Si el vínculo ya se
estableció, la acción aplicable es Revocar. Un fallo distribuido entre commits puede dejar
un par autorizado pero desconectado; nunca se muestra en línea sin confirmación final.

`nbctl mesh node <directorio-privado>` inicia un host propio, sin webview. Devuelve
`{"ready":true}` y recibe una orden JSON por línea. No acepta invitaciones por argumentos.
EOF solicita el cierre ordenado del host. `nbctl mesh status <directorio-privado>` consulta
un perfil sin activar la red ni abrir el llavero; no se conecta al canal administrativo de
otro proceso. La exclusión del perfil impide dos autoridades concurrentes sobre la misma
identidad. Las credenciales del socket local no salen por stdout de estos comandos.

Ejemplo del contenido admitido por stdin (sustituir solo los valores propios):

```json
{"op":"start","listen_ip":"127.0.0.1","port":0,"label":"Mi equipo","discovery":false,"ephemeral":false}
```

Después: status; create_invitation con ttl_seconds; join con uri; confirm con pair_id,
code, accept y scopes; reconnect con peer_id y address opcional; revoke con peer_id; stop.
Las respuestas son status, invitation, ack o error con un código fijo. Solo la respuesta
explícita de creación incluye URI/QR. Los DTO son la fuente exacta del esquema.

Los avisos, estados y campos de edición de Mesh pertenecen a su tarjeta/modal de Conexiones;
los errores operativos usan el toast global. No se imprimen comandos CLI o atajos en la UI.
