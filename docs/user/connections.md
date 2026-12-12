# Conexiones

> **Estado:** Implementado.

La presencia de Sound o Books y la autorización de una capacidad son estados diferentes.
El vínculo propietario exige consentimiento de la app y muestra solo respuestas confirmadas.
Hub no edita su base privada. [Interacción](../architecture/contracts/interaccion.md).

Mesh está desactivado hasta que lo habilites. Una invitación QR/manual caduca y se consume una
sola vez. Compara el código en ambos nodos antes de confirmar los ámbitos. Un anuncio mDNS no
es un vínculo. Revocar persiste la denegación y corta la sesión; una reconexión no cambia la
clave fijada. El alcance actual es presencia de Hub. Véase el [contrato de NB Mesh](../architecture/contracts/mesh.md).

Mesh escucha en el puerto TCP 47830 del equipo. Si el cortafuegos bloquea las conexiones entrantes, autoriza
ese puerto para la red local una sola vez; NB Hub no cambia el cortafuegos por su cuenta. Si otro programa ocupa
el 47830, Mesh arranca en uno libre y la invitación lleva ese puerto.


### Interfaz y cortafuegos

NB Hub propone la dirección IPv4 local que el sistema prioriza para el tráfico. En Conexiones puedes elegir otra interfaz si el teléfono está en una red distinta. La invitación usa la dirección seleccionada y el puerto de escucha efectivo.

Si el cortafuegos impide las conexiones, revisa **Ajustes → Permisos** o el aviso de NB Mesh en Conexiones. El botón **Permitir NB Mesh en el cortafuegos** abre la solicitud de administrador del sistema. NB Mesh usa TCP en el puerto 47830 por defecto y UDP 5353 para descubrimiento. Cuando el puerto TCP está ocupado, el permiso se solicita para el puerto que abrió el servicio.
