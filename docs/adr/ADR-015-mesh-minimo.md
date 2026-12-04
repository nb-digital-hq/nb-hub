# ADR-015: NB Mesh mínimo con identidad separada y TLS 1.3

> **Estado:** Aceptado.
> Alcance y evidencia: se conservan las notas de implementación y plataforma del acta.

Fecha: 2026-11-29. Estado: aceptado e implementado. No modifica las apps propietarias.

## Contexto y frontera

El host local y su canal de adhesión no constituyen una identidad de dispositivo para LAN.
Las claves editoriales tampoco autorizan comunicaciones entre dispositivos. La identidad
Mesh vive en `nb-mesh`, bajo un espacio propio de llavero `NB Mesh`, con clave Ed25519 y
anclaje público persistente. No se importan claves de `nb-identity` ni de distribución.

El supervisor habilita Mesh explícitamente por el canal administrativo privado del host.
Sin esa orden no hay listener, mDNS, desbloqueo del llavero ni conexión de red. Cerrar el
webview conserva el host; detener Mesh/salir/EOF cierra conexiones y descubrimiento.
No se instala un servicio global ni se modifica el inicio de sesión. El cortafuegos no se toca por
su cuenta: Conexiones informa si deja pasar el puerto TCP 47830 y mDNS (UDP 5353), y solo a petición
expresa pide al sistema, con su ventana de administrador (`pkexec`), abrir exactamente esos dos.

## Decisión criptográfica

TLS 1.3, autenticación mutua con prueba de posesión Ed25519, sin 0-RTT. `rustls` valida
CertificateVerify con sus algoritmos de verificación; no se omite esa firma. Se admiten
certificados locales de una sola hoja Ed25519. Se ancla SHA-256 de la clave pública, no el
DER del certificado, para permitir su recreación sin cambiar la identidad. No se confía en
CA públicas, nombres DNS, nombre amigable ni respuestas mDNS para autorizar un nodo.

El cliente fija la huella del destinatario tomada de una invitación transmitida por un
canal que el usuario controla (QR o entrada manual). Un cambio de clave aborta TLS antes
de transmitir el código de invitación. El servidor puede admitir TLS de una clave aún no
confiable solo para presentar una invitación válida; ese handshake no otorga permisos.
La identidad desconocida no puede usar la ruta de reconexión ni consultar datos de dominio.

La clave PKCS#8 se guarda exclusivamente en el llavero nativo. El archivo propio contiene
la referencia, huella y confianza pública, con directorio 0700/archivos 0600, anclaje a
descriptor, no-follow, exclusión y reemplazo sincronizado en Unix. Falta de clave o cambio
respecto del anclaje produce error, sin regeneración silenciosa ni archivo plano alternativo.
Los ensayos portables pueden elegir identidad solo en memoria de forma explícita; no es
fallback del llavero y se identifica como temporal. La validación nativa usa el llavero real.

## Emparejamiento y permisos

Invitación con secreto aleatorio de 128 bits, un uso, TTL máximo de 120 s y cancelación.
Solo se almacena su digest; el secreto se presenta al usuario en QR/URI manual, nunca en
argumentos, logs o archivos de confianza. Se consume al aceptar el intento, antes de la
confirmación; rechazo, caída o expiración requieren nueva invitación. Cinco códigos
incorrectos invalidan la invitación. El código de seis cifras de confirmación deriva del
TLS exporter y el ID del intento; no reemplaza el secreto ni autentica por sí solo.

Ambos extremos deben comparar el código y confirmar explícitamente. Los permisos efectivos
son la intersección de los aprobados por ambos, por dispositivo, aplicación y capacidad.
La versión 1.0 implementa únicamente `nb.hub / mesh.presence`: estado de conexión, sin contenido
personal, transferencias, portapapeles, modelos ni adaptadores supuestos de otras apps.
Una aplicación aislada no recibe ninguna clave privada de Mesh: consulta al host mediante
una credencial local distinta y un permiso restringido al par. Emparejar el dispositivo no
concede permisos globales a todas las apps ni cambia su aislamiento móvil.

## Modelo de amenazas

| Riesgo | Respuesta y límite |
| --- | --- |
| LAN hostil, mDNS falso, mismo nombre o IP reutilizada | mDNS es una pista; el pin de clave y la firma TLS deciden identidad. Un nombre no sustituye la huella. |
| MITM | Pin desde invitación + posesión Ed25519 + comparación de código ligado al canal en ambos extremos. Una invitación debe obtenerse por un canal controlado por el usuario. |
| Robo de invitación antes de usarla | Puede consumirla y causar denegación de servicio; no obtiene confianza sin las dos confirmaciones. TTL y uso único limitan exposición. |
| Repetición o fuerza bruta | Secreto de 128 bits, consumo atómico, límite de intentos, frames acotados y TLS sin 0-RTT. |
| Nodo desconocido/revocado | No accede a reconexión ni presencia autorizada. La revocación conserva una lápida persistente y corta sesiones activas. |
| Cambio de clave o pérdida del llavero | Rechazo; no se reasocia por nombre ni se restablece confianza automáticamente. |
| Cliente local aislado intenta administrar Mesh | El plano administrativo es heredado y privado. Las sesiones locales solo reciben permisos de lectura por par, emitidos por el supervisor. |
| Suspensión, pérdida de red o proceso | Heartbeat y plazos cierran sesiones; la confianza persiste y la reconexión vuelve a verificar las claves y revocación. No bloquea las apps offline. |
| Disco inseguro o fallo de persistencia | No confirmar confianza/revocación que no se guardó. Error al revocar detiene Mesh cuando el almacén no es seguro/escribible. |
| Atacante controla usuario/SO/llavero | Fuera de la frontera: puede manipular procesos y consentimiento. No se promete protección contra el propietario comprometido del equipo. |

No se aceptan rutas arbitrarias, destinos públicos de Internet o capacidades de dominio a
través del protocolo de red. Los mensajes se limitan a 4 KiB, con plazos y conexiones
acotadas. No se serializan errores de librerías, secretos ni datos recibidos en logs.

## Revocación y recuperación

La revocación persiste antes de confirmar y cancela la sesión activa. Una nueva invitación
no elimina una revocación del mismo ID. Se conserva sin reiniciar procesos ni depender de
la UI. La otra punta observa el cierre y no puede restablecer la conexión revocada.
El EOF del supervisor cancela listeners y sesiones antes de terminar el host.

La confianza se confirma por separado en cada dispositivo: una caída entre los dos commits
puede dejar un registro autorizado pero desconectado en un lado. No se anuncia en línea
hasta completar el intercambio final; el usuario puede revocar ese registro incompleto.
No se inventa una transacción distribuida infalible ni se restauran permisos por un timeout.

## Consecuencias y alcance

Se añade un transporte nuevo, con protocolo propio `nb-mesh/1`, coexistente con el protocolo
móvil de Sound. No se cambia ese protocolo ni se comparte su token/clave. La implementación
móvil consumirá el contrato sin copiar secretos entre apps; un nodo de ensayo no es un móvil
publicado. Se registra por separado lo probado en loopback, WebKitGTK, mDNS y cada plataforma.
