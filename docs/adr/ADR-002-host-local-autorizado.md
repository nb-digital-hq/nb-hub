# ADR-002: host persistente supervisado y permisos locales

> **Estado:** Aceptado.
> Alcance y evidencia: se conservan las notas de implementación y plataforma del acta.

Estado: aceptado. Ampliado por ADR-003 para Windows y PID esperado.
Fecha: 2026-11-11.

## Decisión y alcance

El host persiste mientras su supervisor conserve abierto el canal privado de control de la
sesión privada. Atiende conexiones independientes mediante socket Unix en Linux y macOS. El cierre
de un cliente solo cierra su sesión; EOF del supervisor o su orden de cierre termina el
host y cancela sesiones. No se instala un servicio de inicio automático del sistema.

El supervisor es la raíz de confianza local: crea autorizaciones efímeras, entrega las
credenciales por canales privados y puede revocarlas. El cliente no elige ni declara una
identidad para autenticarse. Una credencial identifica un principal aprobado por el
supervisor, no un binario firmado ni una instalación oficial de NB.

En esta etapa los únicos permisos son consultar salud y listar capacidades. No se admiten
operaciones de dominio, proveedores ni acceso a datos de Sound. El supervisor no es aún
la interfaz final de consentimiento y no se distribuyen credenciales a apps reales.

## Transporte Unix

Se crea atómicamente un directorio nuevo de nombre aleatorio bajo `/tmp`, modo 0700,
y dentro un socket 0600. No se reutilizan nombres ni se eliminan rutas anteriores al
arranque. Servidor y cliente comprueban credenciales de usuario del peer mediante Tokio;
el cliente valida además tipo, dueño y permisos del directorio y socket antes de conectar.

El servidor no confunde ese UID con identidad de aplicación: requiere además credencial.
La comprobación mutua del UID y la ruta privada protege el intercambio frente a otros
usuarios sin privilegios. No protege frente a administrador ni código malicioso que ya
pueda leer la memoria o modificar archivos del mismo usuario.

La ruta se entrega al supervisor por stdout privado, nunca por registro. Se elimina el
socket y se intenta eliminar exclusivamente su directorio al finalizar normalmente; no
se usa eliminación recursiva. Una caída abrupta puede dejar un directorio inerte. No se
borra automáticamente porque no se debe adivinar propiedad a partir de un prefijo.

La restricción inicial de Windows se amplía en [ADR-003](ADR-003-transporte-windows.md):
hay una implementación experimental de named pipes con ACL restringida al usuario,
rechazo de clientes remotos y verificación del servidor. Se requieren pruebas nativas
antes de declarar soporte validado; no hay fallback TCP.

## Autorización y revocación

Credenciales: 32 bytes del generador criptográfico del sistema, codificados en hexadecimal.
El registro guarda solo SHA-256; la comparación de digests usa `subtle`. Las credenciales
y buffers de framing propios se limpian con `zeroize` al liberarse. Esto reduce restos en
memoria; no promete borrar todas las copias internas del serializador ni buffers del SO.

Se asignan principal, permisos, identificador de autorización y caducidad de 15 minutos
medida con reloj monotónico. El máximo es 128 autorizaciones activas; las caducadas se
retiran al emitir nuevas. No se escriben secretos en disco, argv, variables de entorno ni
logs. La respuesta de emisión contiene el secreto solo en el canal privado del supervisor.

El host autentica antes de negociar IPC v1. Revisa vigencia y permiso para cada solicitud.
Un cambio posterior de revocación tiene efecto en la siguiente comprobación de autorización;
no se promete cancelar operaciones que ya fueron admitidas. Actualmente no hay trabajos de
dominio en curso. Las sesiones revocadas/caducadas se rechazan al siguiente comando o terminan
por inactividad. Se usa el mismo rechazo para credencial desconocida, caducada o revocada.

`shutdown` de IPC v1 solo termina la conexión del cliente autenticado. Únicamente el canal
de control del supervisor puede terminar el host entero. Los secretos nunca se reflejan
en errores. Los permisos no admiten comodines ni operaciones arbitrarias.

## Límites y concurrencia

Frames limitados por IPC v1. Hasta 16 sesiones concurrentes aceptadas, cada una con sus
plazos de autenticación, negociación, lectura y escritura. Las conexiones adicionales
quedan sujetas al backlog del SO. Un cliente inválido no termina el host ni otras sesiones.
El canal del supervisor se lee en su propio futuro para no cancelar frames parciales al
aceptar clientes. El supervisor puede permanecer inactivo: su EOF controla la vida del host.

## Dependencias

Se añaden `getrandom` (entropía del SO), `sha2` (hash de credenciales), `subtle` (comparación),
`zeroize` (limpieza de buffers), y `rustix` con función de proceso en Unix (UID efectivo
sin introducir unsafe propio). Tokio habilita red y sincronización. Versiones resueltas
en `Cargo.lock`; ninguna dependencia proviene de copiar código de Sound.

## Decisiones relacionadas

- Transporte Windows y PID esperado: [ADR-003](ADR-003-transporte-windows.md).
- Instalaciones verificadas y consentimiento: [ADR-010](ADR-010-instalaciones-por-usuario.md).
- Capacidades con permisos por app, ámbito y operación: [ADR-006](ADR-006-host-y-escritorio.md).
- Confianza persistente: [ADR-013](ADR-013-adhesion-persistente.md).

El [contrato de host](../architecture/contracts/host-local.md) define los mensajes exactos.
