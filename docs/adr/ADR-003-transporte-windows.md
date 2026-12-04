# ADR-003: named pipes y validación de servidor en Windows

> **Estado:** Aceptado.
> Alcance y evidencia: se conservan las notas de implementación y plataforma del acta.

Estado: implementado experimentalmente y comprobado por tipos/Clippy; falta validación nativa Windows.
Fecha: 2026-11-11.

## Decisión

Conservar autorización, revocación, protocolo y supervisión comunes. Separar únicamente
creación, conexión, identidad del peer y cierre del transporte por sistema operativo.
Unix mantiene directorio/socket privados. Windows usa named pipes locales de nombre
aleatorio, con primera instancia exclusiva, handles no heredables y clientes remotos
deshabilitados.

La DACL es protegida y concede acceso solo al SID del usuario del token del proceso;
el propietario también se fija explícitamente a ese SID. No se usa la DACL predeterminada
ni se concede acceso a Everyone, Authenticated Users o un grupo de administradores.

El cliente recibe la ruta y el PID esperado del supervisor por un canal privado. Antes
de enviar la credencial compara el PID real del servidor con el esperado y comprueba su
SID. La identidad esperada no procede de una declaración del propio servidor. En Unix se
añade también la comparación del PID del peer al control de UID existente.

El SID/UID autentica al usuario y el PID al proceso esperado; ninguno acredita procedencia
de una aplicación instalada; eso lo resuelven las firmas y el registro de instalaciones de
ADR-010 y el consentimiento de ADR-006. Se mantienen los límites del modelo de amenazas de ADR-002.

## APIs y dependencias

Solo en Windows: `interprocess` con Tokio para crear pipes y consultar PID, `windows-token`
para consultar SID con TOKEN_QUERY, `widestring` para SDDL y `windows-sys` para constantes.
Las operaciones de FFI permanecen en dependencias; el proyecto mantiene `unsafe_code = forbid`.
Se revisaron los métodos de las versiones resueltas antes de usarlos. No se utiliza
impersonación ni se habilitan privilegios para inspeccionar otros procesos.

El cliente abre el pipe con I/O solapada y SECURITY_IDENTIFICATION | SECURITY_SQOS_PRESENT,
sin conceder al servidor impersonación plena. Solo admite rutas locales con el prefijo
del proyecto y sufijo hexadecimal esperado. Reintenta ERROR_PIPE_BUSY con espera asíncrona
dentro de un plazo total, sin bloquear un hilo indefinidamente.

## Escritura y cierre acotados

El adaptador completa las escrituras al entregarlas al kernel, sin invocar el flush de
consumo remoto de interprocess. Evita su limpieza diferida mediante `assume_flushed` al
destruir el stream. No se crean tareas de FlushFileBuffers que puedan sobrevivir a un
timeout por culpa de un cliente que no lee.

Al terminar una sesión Windows, el servidor conserva el pipe hasta EOF del cliente o un
plazo de 5 segundos. Esto permite consumir la respuesta final antes de cerrar el extremo
servidor, sin esperar ilimitadamente. No hay ACK nuevo ni reintento implícito de operaciones.
Una respuesta perdida sigue siendo un resultado desconocido; los contratos de dominio
deberán reconciliarlo según el contrato de interacción.

## Validación requerida

- Mantener verdes las pruebas y el recorrido real de Linux tras separar transportes.
- Comprobar tipos y compilación Windows con su target Rust cuando esté disponible.
- Ejecutar en Windows permisos, revocación, identidad del servidor, sesiones, cierre y
  rechazo de rutas remotas; incluir pruebas del descriptor configurado.
- Registrar por separado compilación cruzada, CI definida y ejecución nativa comprobada.

Una compilación cruzada correcta no verifica el comportamiento del kernel de Windows: por eso
la CI ejecuta estas pruebas en un runner Windows nativo.
