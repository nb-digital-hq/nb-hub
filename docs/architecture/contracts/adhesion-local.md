# Adhesión local con identidad persistente

> **Estado:** Aplicable.

Núcleo y canal implementados en `nb-capability` e integrados en NB Hub y en las tres apps.
Decisión: [ADR-013](../../adr/ADR-013-adhesion-persistente.md). No sustituye al contrato móvil.

## Frontera de confianza

Una identidad Ed25519 por instalación de Hub vive en el llavero del SO. La
referencia pública local no concede acceso. Antes de enviar identidad o prueba, el
cliente comprueba UID/SID y PID del servidor con el transporte local existente. El
propietario obtiene el PID cliente del socket/named pipe, nunca de su mensaje.

El anuncio de descubrimiento será metadato operativo público. No es autoridad para
otorgar permisos ni sustituye la comprobación del ejecutable propietario. El canal no
lee archivos privados ni bases de otras apps. La custodia no promete aislar procesos
maliciosos del mismo usuario ni administradores.

## Prueba de posesión, versión 1

Los mensajes usan el framing local de 64 KiB, con I/O de cinco segundos. El primer
mensaje es `{method: attach, version: 1, client: <clave pública>, access: <permisos>}`. El propietario
responde `status: challenge` con un desafío nuevo. Esquemas cerrados rechazan campos
desconocidos, también en permisos, participantes y recurso, sin cambiar la política
de extensiones del protocolo histórico de recursos.

El desafío incluye esquema, clave pública del cliente, clave completa de recurso,
permisos `read/change/observe`, nonce aleatorio de 128 bits y los PID cliente/propietario.
El cliente comprueba todos los valores esperados antes de firmar. Ed25519 firma la
serialización tipada precedida por `NB-LOCAL-ATTACH-V1` y byte nulo. No se ofrece firma
de bytes arbitrarios ni se usa la clave editorial de releases.

El propietario consume el desafío en el primer intento, válido o inválido. Rechaza
repetición, firma inválida, claves débiles y caducidad. La vigencia es de 60 segundos;
se comprueban tanto reloj monotónico como tiempo civil. Cualquiera que agote el plazo
invalida la prueba; un reloj civil anterior a su emisión también la invalida. Así se
cubre la suspensión normal aunque el monotónico se detenga. No se ofrece una garantía
contra manipulación privilegiada simultánea del reloj y la suspensión.

`VerifiedClient` acredita posesión y ámbitos de esa prueba; no es una concesión y no
se puede deserializar. El propietario debe volver a comprobar su vigencia antes de
aceptar, incluida cualquier espera de consentimiento. El cliente espera como máximo
60 segundos la decisión. Rechazos tipados: rejected, busy, unavailable, expired, revoked.
Errores y Debug no incluyen claves privadas, firmas, contenido o rutas personales.

`{method: activate, version: 1}` solicita mostrar la ventana. Su respuesta
`activation_requested` confirma recepción, sin emitir credenciales ni prometer foco
forzado en Wayland. Se comprueban usuario y PID del peer también en esa operación.

## Identidad en el servicio y administración asíncrona

El proceso que prueba posesión es `nb-service`, el mismo que consulta el puerto de Sound.
La interfaz configura su directorio propio de identidad por la tubería administrativa,
con ruta redactada en Debug. Configurar no crea claves ni abre el llavero. La ubicación
permanece fija mientras vive ese host. La clave editorial sigue fuera de este mecanismo.

`begin_attachment`, con consentimiento explícito, admite únicamente el recurso de frecuencia
conocido. Comprueba ejecutable y PID de proceso propietario antes de cargar identidad;
en Linux también distingue el TGID de los identificadores de hilos accesibles en `/proc`.
Inicia un trabajo acotado, cuyo estado se consulta con `attachment_status` y se cancela con
`cancel_attachment`. Hay un trabajo activo como máximo. Esperar llavero o consentimiento
no bloquea la administración del host ni mantiene el mutex del escritorio entre consultas.

Un estado pendiente no registra capacidades. El trabajo solo declara conexión después del
bootstrap consentido y de verificar el recurso real a través del puerto. La interfaz emite
entonces sus permisos de consumidor. Cerrar, cancelar o revocar cierra el control privado y
retira el registro. La cancelación espera la retirada antes de permitir otro trabajo.
EOF del propietario también retira la ruta. El escritorio deja de esperar a los 120 segundos.

## Instancia y descubrimiento en Linux y Windows

Sound adquiere un bloqueo propio antes de restaurar o abrir su biblioteca. Una segunda
apertura solicita activación y sale sin crear otra autoridad. El anuncio operativo vive en
un espacio por usuario. En Linux se comprueban el propietario, los permisos 0700 y 0600
y la ausencia de enlaces simbólicos y hardlinks. En Windows la raíz es
`%LOCALAPPDATA%/nb-local`, con `TEMP` como respaldo y para pruebas. Los directorios del
anuncio y los archivos rechazan puntos de reanálisis, incluidas las junctions. La publicación
reemplaza el anuncio de forma atómica y el archivo de bloqueo se conserva entre instancias.

El perfil usa un identificador opaco derivado de la ruta canónica; la ruta no se anuncia.
El perfil normal publica además el alias `default` si está disponible. QA usa solo el perfil
aislado. Hub deriva el perfil QA a partir de los bytes de la ruta canónica en Linux
y de su representación UTF-16LE en Windows. El anuncio contiene versión, PID, endpoint y recurso. Hub verifica el ejecutable
antes de usarlo; un proceso desaparecido se trata como ausencia y permite un nuevo arranque.
No se borra un anuncio ajeno para suplantar una instancia. La admisión está limitada a cuatro
conexiones por segundo, dieciséis tareas y una solicitud visible de consentimiento.

## Sesión autorizada

Solo después de comprobar o conceder permisos, el propietario enlaza un `port::Session`
y responde `status: accepted` con bootstrap efímero por el canal autenticado. El cliente
conserva ese stream como control privado, envía renovaciones y lo cierra al desconectar.
El puerto está enlazado antes de anunciarlo, evitando la carrera de creación.

`Session::bind_authorized` comprueba recurso, vigencia y PID cliente. Aplica lectura,
cambio y observación en cada solicitud. Hello 1/2 devuelve una instantánea: estos puertos
requieren lectura; un ámbito sin lectura se rechaza. Una credencial por sí sola no permite
usar el puerto desde otro PID. El bootstrap por stdin conserva su contrato anterior.

La sesión conserva el plazo de 900 segundos y renovación privada. Su señal de revocación
cierra puerto y conexiones, incluidas observaciones pendientes. Perder el emisor también
cierra la sesión. Una operación ya admitida puede terminar su transacción; no se promete
deshacer commits y el consumidor debe reconciliar una respuesta perdida. Sound permanece
operativo al cerrar el enlace. La concesión recordada se administra exclusivamente en Sound.

## Registro y consentimiento del propietario

Sound implementa el registro SQLite separado de la biblioteca y de su ZIP. Toda escritura
usa una transacción inmediata. Una concesión se liga a instalación propietaria, recurso,
identidad cliente y operaciones. Revisión por identidad y generación por recurso impiden
que un diálogo antiguo vuelva a autorizar después de revocar, incluso si todavía no había
fila de ese cliente. Una ampliación de ámbitos necesita consentimiento nuevo.

La solicitud visible espera hasta 45 segundos; cerrar el cliente la retira. «Permitir y
recordar» espera a confirmar persistencia antes de responder con éxito al puente de Sound.
En Ajustes → Privacidad se revocan las autorizaciones recordadas; permitir nuevas solicitudes
conserva las revisiones y exige confirmación otra vez, sin recuperar permisos antiguos.
La señal de revocación se publica después del commit. Un fallo de persistencia no finge
revocación ni cierra una concesión como si ya se hubiera guardado.

El bootstrap heredado por stdin conserva su uso y semántica; no representa por sí solo una
autorización recordada. El consentimiento persistente corresponde a la adhesión nueva.
Las pruebas de registro y respaldo pasaron con fixtures; falta registrar el recorrido real
de ambas ventanas y la validación/publicación por plataforma. La adhesión nueva se habilita
en Hub para Linux y Windows. En Windows, la comprobación de ejecutable y PID mediante
CIM usa PowerShell sin consola y con un plazo acotado. El descubrimiento solo lee el
anuncio. Una reconexión automática requiere un anuncio presente y el host verifica
su PID antes de iniciar la negociación. Cada aplicación propietaria debe publicar el
anuncio y atender el transporte de adhesión. Queda pendiente validar el recorrido
con instaladores reales en Windows. Las demás plataformas conservan el enlace heredado.

## Compatibilidad con el enlace anterior

En Linux, Sound admite el bootstrap anterior únicamente hasta la primera decisión
persistente del perfil. Conceder o revocar bloquea esa vía, cierra sus sesiones
y conserva el bloqueo al reiniciar, restaurar biblioteca o permitir nuevas solicitudes.
No se recupera acceso revocado arrancando Sound desde Hub. Cada operación del
puerto heredado comprueba la misma señal revocable; una escritura admitida antes del
commit puede terminar. Si el registro no abre, no se habilita ese puerto.
