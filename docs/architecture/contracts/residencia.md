# Ventana, bandeja y servicio residente

> **Estado:** Aplicable.

Implementado en el supervisor de escritorio de NB Hub.

## Autoridad y ciclo de vida

El proceso Tauri `nb-hub` es el supervisor nativo por sesión de usuario. Posee la
bandeja, el estado Rust del escritorio, los trabajadores de distribución y descubrimiento
y el canal administrativo heredado del hijo `nb-service --host`. El servicio conserva el
bus autorizado; no adquiere UI, HTTP ni lógica de dominio de las aplicaciones.

La ventana `main` es una presentación prescindible. Ajustes → General decide si cerrarla deja
Hub en la bandeja (`resident.json`, activado de fábrica) o lo termina. Cuando se queda, el cierre
la destruye, incluido su webview; no se oculta una página que siga sondeando. La ausencia
de ventanas no termina el supervisor. En Linux se usa la API pública de WebKitGTK para
terminar el proceso de contenido antes de destruirlo: eliminar el widget por sí solo
puede conservar ese proceso en caché. El contexto puede conservar su proceso auxiliar de
red, sin página ni peticiones automáticas. El canal privado, su host y la renovación de permisos
se conservan en Rust. No se transfieren credenciales a archivos, argumentos ni bandeja.

Abrir desde bandeja o una segunda ejecución reconstruye una sola ventana, o enfoca la
existente. La creación y destrucción se serializan fuera del hilo de eventos para evitar
reentradas y el bloqueo documentado de WebView2 al construir desde callbacks síncronos.
Apariencia, escala, densidad y última vista se recuperan de las preferencias existentes.
«Ver conexiones» solicita esa vista aun cuando el webview todavía no está montado.

La bandeja ofrece abrir, estado confirmado del servicio, ver conexiones y salir. El estado
se comprueba mediante Ping autenticado con concesión mínima y revocación posterior. No se
registra un proveedor de ensayo ni se utiliza un PID vivo como prueba de IPC saludable.
El arranque y la comprobación periódica ocurren sin depender del montaje de Svelte.

«Salir de NB Hub» reclama la exclusión del gestor, cancela sesiones temporales y
solicita Shutdown al host. Espera su salida antes de terminar. Una instalación, reemplazo
o enlace pendiente impide ese cierre: se conserva el proceso y se abre la ventana con
aviso para resolver la operación. Las apps propietarias continúan independientemente.
La autoactualización conserva su exclusión y reinicio explícito; la política de última
ventana no intercepta los exit/restart programáticos del instalador.

## Ausencia de bandeja

En Linux se comprueban el propietario de `org.kde.StatusNotifierWatcher` y su propiedad
`IsStatusNotifierHostRegistered`, además de la creación del icono. Crear un objeto de bandeja
no acredita que exista un panel que lo presente. La comprobación se repite al cerrar.
Sin panel disponible, cerrar termina ordenadamente Hub y el host; Ajustes explica ese
comportamiento. Si el panel desaparece durante la residencia, el siguiente control vuelve
a abrir la ventana para mantener un acceso visible. Una segunda ejecución sigue siendo
una vía de recuperación. En macOS y Windows la CI comprueba la creación nativa; no se ha
recorrido en un escritorio real.

No se instala un daemon global ni se modifica el inicio de sesión. El servicio depende
de su supervisor, conserva EOF como límite de autoridad y no se desacopla de su canal de
control. NB Mesh recuerda si estaba en marcha y se reanuda al arrancar
([mesh](mesh.md)).

## Presencia para las apps de la suite

Mientras NB Sound, NB Books o NB SelfCare estén abiertas, Hub se mantiene en segundo plano.
El acuerdo vive en la carpeta compartida `<datos de usuario>/nb-digital/hub`:

| Archivo | Significado |
|---|---|
| `hub.lock` | Hub lo mantiene bloqueado mientras vive; el sistema lo libera si el proceso termina por cualquier causa |
| `hub-ruta` | El ejecutable con el que volver a arrancarlo |
| `salida-voluntaria` | Se cerró desde «Salir de NB Hub»; las apps no lo reabren |
| `actualizando` | Hub se está reemplazando; las apps esperan hasta 180 s |

Cada app comprueba el bloqueo cada 4 s y, si falta, arranca `hub-ruta` con `--segundo-plano`,
que inicia el supervisor y el servicio sin abrir ventana; tras cada arranque espera 20 s antes de
reintentar. Sin Hub
instalado no se hace nada: cada app funciona completa por su cuenta. La variable `NB_SIN_HUB`
desactiva la vigilancia en pruebas.

## Trabajo en reposo

El frontend y sus sondeos desaparecen al destruir el webview. Rust comprueba host/permisos
y bandeja cada 60 s; la vigilancia de disco conserva eventos nativos agrupados y
reconciliación acotada del descubrimiento. No se lanzan consultas de red automáticas. La pérdida del host
invalida las sesiones anteriores; el siguiente control puede crear un host vacío nuevo,
sin restaurar permisos ni consentimientos por suposición.

Las descargas e instalaciones ya solicitadas pertenecen a los trabajadores Rust y continúan
sin ventana. Sus recibos/diarios y la exclusión existente siguen siendo la autoridad. La
reapertura consulta el estado confirmado; no simula éxito por una respuesta perdida.

## Normativa visual

Se incorpora exactamente el JSON canónico de 100 temas: 70 de apps y 30 personales.
La presentación sigue Hub, Books, SelfCare, Sound, Capital, Vault, Memory y personal.
El selector y la vista completa consumen el mismo orden; MCU solo deriva roles ausentes.
No se modifica la clave de persistencia ni los IDs de temas existentes.

No se muestran atajos en buscadores, botones ni sus tooltips. Los controles locales de
teclado se explican exclusivamente en Ajustes → Controles. No se registran atajos
globales del sistema que capturen teclas de otras apps.
