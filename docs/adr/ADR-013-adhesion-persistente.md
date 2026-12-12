# ADR-013: autorización persistente por instalación propietaria

> **Estado:** Aceptado.
> Alcance y evidencia: se conservan las notas de implementación y plataforma del acta.

Fecha: 2026-11-12. Estado: dirección elegida por NB Digital; contrato y pruebas en diseño.
Se amplía la propuesta de adhesión: Se eligió
recordar la autorización entre sesiones, con revocación persistente.

## Identidades y autoridad

La clave editorial de release permanece exclusivamente en CI. No identifica procesos ni
se copia a clientes. Cada instalación de Hub crea una identidad criptográfica propia
para demostrar continuidad entre sesiones. La parte privada reside en el llavero del SO;
la pública puede persistirse como metadato local. Un llavero ausente/bloqueado no provoca
repliegue a una clave en texto plano ni impide abrir las apps de manera independiente.

Sound conserva las concesiones y su revocación, vinculadas a esa identidad, a su propia
instalación y a las operaciones autorizadas. El hub no abre su base ni escribe sus permisos.
El primer enlace requiere consentimiento en Sound antes de emitir credenciales. Nombre,
ruta, PID, descubrimiento y firma editorial por sí solos no conceden acceso al dominio.

## Autorización y sesión

Cada adhesión prueba posesión de la clave mediante un desafío nuevo del propietario,
de un solo uso, acotado en tiempo y ligado al protocolo, instancia y operaciones solicitadas.
Se usa una implementación mantenida de Ed25519; no se implementa un algoritmo propio.
El transporte mantiene identidad UID/SID y PID del peer. Las firmas tienen separación de
dominio respecto a Mesh, artefactos y capacidades; no se ofrece un oráculo de firma genérico.

Una concesión recordada permite emitir una sesión temporal con los permisos todavía
vigentes; no convierte la credencial efímera en indefinida. Se conserva caducidad,
renovación privada y estado confirmado del propietario. Cambiar identidad, perder la clave
o pedir operaciones adicionales requiere autorización nueva en Sound.

Cerrar Hub termina las sesiones, conservando la concesión recordada. Revocar desde
Sound persiste el cambio, termina enlaces activos e impide adhesiones/renovaciones
posteriores. Una escritura ya ejecutándose conserva la semántica actual: no se promete
deshacerla; una respuesta perdida se reconcilia, sin repetir la edición a ciegas.

El llavero protege almacenamiento y acceso del usuario; no se presenta como aislamiento
frente a un proceso malicioso con el mismo usuario o con privilegios de administrador.
La confianza persistente es por instalación/operación, no una confianza universal en la suite.

## Implementación y condiciones de cierre

Requiere adaptar Sound para canal de adhesión, consentimiento y concesiones revocables;
gestionar instancia única/activación sin duplicar su dominio; y añadir identidad del hub.
La aplicación independiente conserva reproducción, datos, respaldos y contrato móvil.
Se documentarán protocolo, límites, migración, recuperación y funciones reales antes
de implementar los cambios de propietario. Una nueva release se valida antes de publicar.

Pruebas obligatorias: primer consentimiento, rechazo, reentrada tras reiniciar, identidad
distinta, desafío repetido/vencido, ámbitos ampliados, revocación persistente y con sesiones
activas, fallos del llavero, caída/reconexión y autonomía de Sound. Los fixtures no cierran
el recorrido de dos procesos reales ni la validación nativa de las otras plataformas.
