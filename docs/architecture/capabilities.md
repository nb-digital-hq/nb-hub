# Arquitectura y propiedad de las capacidades

> **Estado:** Aplicable.

## Principio rector

Cada aplicación es propietaria de su dominio. NB Hub y NB Mesh permiten descubrir, consultar,
controlar y reflejar capacidades autorizadas. La integración conserva el comportamiento
propio de la aplicación y sus contratos existentes.

Ejemplos: NB Sound reproduce y respalda su biblioteca; NB Books interpreta sus anotaciones;
NB SelfCare valida sus registros. NB Hub solicita operaciones a sus propietarios.

Exponer una función puede requerir un adaptador y notificaciones dentro de la app. Esa
adaptación no traslada la función a NB Hub ni la sustituye por otra implementación.

## Límites

| Pieza | Responsabilidad | Autoridad sobre datos |
| --- | --- | --- |
| NB Hub | Presentación, gestión de instalaciones y solicitudes del usuario | Su configuración y registro de instalaciones |
| Servicio local | Conexiones locales, registro de capacidades y encaminamiento autorizado | Metadatos operativos mínimos |
| NB Mesh | Confianza entre dispositivos y transporte autorizado | Identidades, autorizaciones y estado de conexión |
| Aplicación | Validación, ejecución, persistencia y estado de sus capacidades | Sus propios datos y reglas |

El servicio local vive por sesión de usuario, sin privilegios administrativos. El supervisor
de NB Hub lo arranca y lo mantiene mientras la sesión está abierta. En Linux y macOS el
transporte es un socket Unix en un directorio privado; en Windows, un named pipe local con
DACL explícita. El punto de encuentro persistente (`rendezvous`), que permite a una app
abierta por su cuenta adherirse al servicio, está habilitado en Hub para Linux y Windows
cuando la app propietaria publica un anuncio compatible. macOS conserva la conexión por
arranque desde Hub. El recorrido con instaladores de Windows sigue pendiente de validación.
Véanse el [contrato de adhesión local](contracts/adhesion-local.md),
[ADR-001](../adr/ADR-001-arranque-local.md), [ADR-002](../adr/ADR-002-host-local-autorizado.md),
[ADR-003](../adr/ADR-003-transporte-windows.md) y el [contrato de host](contracts/host-local.md).

El escritorio usa Tauri 2, Svelte 5 y TypeScript para la interfaz, y Rust para los
servicios. La interfaz está en `apps/desktop`, con su lockfile de frontend y su
`Cargo.lock`; la base Rust tiene su propio workspace.

`nb-capability` es una biblioteca para el proceso propietario, no un servicio central de
datos. Implementa coordinación y observación; el adaptador de la app implementa su
transacción y validación. Véanse su [contrato](contracts/recursos.md) y el
[ADR-004](../adr/ADR-004-recursos-versionados.md).

## Autonomía y ciclo de vida

- Una app conserva su uso independiente sin NB Hub ni NB Mesh.
- Cerrar una ventana no equivale a detener todos los servicios autorizados.
- Un servicio de dominio pertenece a su aplicación, aunque NB Hub pueda solicitar su inicio.
- NB Hub no abre una app en silencio ni extrae su motor para suplir una capacidad ausente.
- App detenida, desconexión, incompatibilidad y permiso denegado son estados distintos.
- El último estado conocido puede conservarse como caché, identificado como desactualizado.

No se promete ejecución en segundo plano idéntica entre escritorio, Android e iOS.
Cada capacidad anuncia sus condiciones reales de disponibilidad.

## Configuración y control compartidos

Existe una sola autoridad por ajuste y ámbito. Cambiar la frecuencia de respaldo de NB Sound
desde NB Hub solicita a NB Sound la misma operación de dominio que usa su interfaz.
NB Hub refleja la respuesta confirmada. Los cambios realizados desde la app se notifican
a los consumidores autorizados. Véase el [contrato de interacción](contracts/interaccion.md).

Los ajustes se identifican también por dispositivo e instalación: cambiar el respaldo de
NB Sound en el ordenador no cambia el del móvil. Compartir un ajuste entre dispositivos
requiere que la aplicación defina esa semántica.

## Expansión y privacidad

La integración se realiza por capacidad y versión. Instalar una app no obliga a desplegar
toda la suite a la vez, y NB Hub no necesita conocer sus tablas privadas.

Una app se incorpora cuando existe una capacidad implementada con contrato y pruebas.
Búsqueda, actividad y respaldos conjuntos consumen proyecciones o exportaciones explícitas
de sus propietarios. No hay una base de datos de dominio común.

NB Mesh distingue la confianza en un dispositivo del permiso para acceder a cada capacidad.
El descubrimiento de red no autentica. Las apps móviles conservan su aislamiento; no se
comparten claves privadas entre ellas para simular un emparejamiento universal.

## Instalación y actualización

La gestión de binarios es responsabilidad del gestor de instalaciones. Los datos y sus
migraciones pertenecen a cada app. Una instalación tiene una sola autoridad activa de
actualización, coordinada con el actualizador de la propia app.

Catálogo y artefactos van firmados, las interrupciones se recuperan y desinstalar conserva
los datos por defecto. Volver a una versión anterior tiene en cuenta la compatibilidad de
datos; reemplazar el ejecutable no basta.

## Aplicaciones conectadas

NB Sound, NB Books y NB SelfCare se integran con su propio adaptador, su clave editorial y su
catálogo firmado. Las fichas de [NB Sound](integrations/nb-sound.md),
[NB Books](integrations/nb-books.md) y [NB SelfCare](integrations/nb-selfcare.md) describen qué
capacidades expone cada una. El [registro privado](contracts/registro-local.md) recibe
vínculos comprobados del supervisor, filtra el catálogo y separa permisos por operación y
clave de instalación. La interfaz no habla directamente con bases de datos ni abre puertos de
las apps: envía solicitudes al servicio, y la observación le entrega estados confirmados.

El transporte común vive en `nb-protocol::local`; la autorización del servicio y el dominio
del propietario están separados. El puerto de desarrollo de [ADR-005](../adr/ADR-005-enlace-de-desarrollo.md)
solo existe en compilaciones de desarrollo.

## Preparación de paquetes

`nb-distribution` prepara contenidos publicados bajo solicitud explícita del consumidor.
No depende del servicio, no incorpora HTTP a su protocolo local ni modifica instalaciones.
`InstallationStore` gestiona por separado su almacén privado de binarios. El índice incluido
fija bytes, firmas y claves revisadas; la caché verifica de nuevo lo publicado. Véanse el
[contrato](contracts/distribucion.md), el [ADR-008](../adr/ADR-008-preparacion-de-paquetes.md),
la [renovación de sesiones](../adr/ADR-009-sesiones-renovables.md) y el
[almacén por usuario](../adr/ADR-010-instalaciones-por-usuario.md).

El [catálogo remoto](contracts/catalogo-remoto.md) de cada app añade metadatos firmados por su
propietario y un índice privado con emisión y versión monótonas. La consulta de red es
explícita; el arranque solo carga lo verificado en local. La caducidad retira ofertas y
conserva las pruebas necesarias para verificar instalaciones ya aceptadas. La firma de una
app no autoriza paquetes de otra ni de NB Hub.

## Actualización propia

NB Hub tiene su propia autoridad editorial y actualiza sus componentes con el instalador
nativo de Tauri. El servicio no adquiere acceso HTTP ni autoridad de publicación. La
operación toma la exclusión del gestor, cierra su sesión con el propietario y espera al
servicio antes del reemplazo. La instancia única evita ventanas con servicios duplicados.
Véanse el [ADR-014](../adr/ADR-014-autoactualizacion-propia.md) y su
[contrato](contracts/autoactualizacion-hub.md).

## Supervisor residente

El supervisor Tauri conserva el estado Rust y el servicio hijo después de cerrar la ventana.
La bandeja reconstruye la ventana bajo demanda; no se mantienen sondeos ocultos en la
interfaz. El [contrato residente](contracts/residencia.md) define arranque, recuperación,
salida con exclusión y límites.

## NB Mesh

`nb-mesh` concentra identidad, confianza y transporte entre dispositivos. El servicio
arranca sin red y NB Mesh se habilita de forma explícita; cerrar la ventana no detiene una
red ya habilitada. Las credenciales de clientes locales están separadas de las claves
privadas de nodo. La versión 1.0 ofrece presencia, con autorización por par y ámbito
`nb.hub / mesh.presence`. El [ADR-015](../adr/ADR-015-mesh-minimo.md) y el
[contrato](contracts/mesh.md) definen confirmación bilateral, fijación de clave, límites,
custodia, revocación y reconexión.

## Recursos compartidos

`nb-models` administra el catálogo editorial aceptado y los bytes compartidos mediante la
caché verificada de distribución. `nb-backup` cifra y autentica exportaciones explícitas;
no abre bases de otras apps. `nb-ports` define los puertos NB Cloud y NB Turbo con sus
estimaciones locales; en la versión 1.0 no incluye conectores remotos. El servicio coordina
esos dominios por un canal administrativo privado y expone al consumidor solo referencias
de modelos y estimaciones autorizadas. El [ADR-016](../adr/ADR-016-recursos-locales-y-puertos.md)
documenta la decisión y sus amenazas.

## Plataformas

Linux es la plataforma comprobada de extremo a extremo. Las compilaciones de Windows y macOS
pasan la integración continua nativa (formato, análisis estático y pruebas), pero se
publican marcadas como sin probar en escritorio real y sin firma del sistema operativo.
