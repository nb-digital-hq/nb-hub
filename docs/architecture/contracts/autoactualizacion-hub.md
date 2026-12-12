# Actualización propia de NB Hub

> **Estado:** Aplicable.

Implementado y comprobado en Linux con paquetes firmados de la release publicada.

## Autoridad y alcance

Hub se actualiza mediante el instalador nativo de Tauri Updater 2.14.1. La clave
pública es exactamente `distribution/hub.pub`; no se crea otra identidad ni se usa
la de Sound. `requireSignedVersion` está activo y `allowDowngrades` desactivado. El
verificador exige que el comentario autenticado de la firma corresponda a la versión
anunciada. El frontend no puede cambiar clave, comparador, destino o URL.

El motor reemplaza la aplicación y sus componentes incluidos en el paquete. Se conserva
el formato instalado: deb/rpm/AppImage en Linux, NSIS/MSI en Windows y app en macOS.
El tar Linux incluye `usr/bin/nb-hub.portable` y no se autoactualiza como deb, aunque comparta su ejecutable. Los ejecutables sin marcador de bundle y las AppImage extraídas sin el archivo original tampoco se autoactualizan.
La generación de paquetes no acredita instalación ni recorrido nativo en otros sistemas.

## Canal y privacidad

La consulta es explícita desde Ajustes → Actualizaciones. Abrir el programa o esa vista
solo consulta el estado local. No hay descargas ni instalaciones automáticas al arrancar.
La etapa editorial genera `hub-update.json` después de verificar el inventario
firmado y los ocho paquetes. Anuncia seis destinos compatibles con el actualizador,
cada uno con URL y firma del paquete correspondiente. El catálogo de actualización no
sustituye el inventario histórico firmado.

El destino es el activo `hub-update.json` de la última release estable de
`nb-digital-hq/nb-hub`. La app no incluye credenciales; una respuesta inaccesible se muestra
como canal no disponible, nunca como versión al día.

Sin conexión, «Elegir paquete firmado» abre
un diálogo nativo para escoger el catálogo JSON. Busca el paquete vecino por su nombre
editorial, limita su lectura y verifica sus bytes con la misma clave y versión. El
catálogo y el instalador deben estar en la misma carpeta. No instala al seleccionar.

La instancia única se registra antes de los demás plugins. Una segunda apertura solicita
el foco de la ventana existente y termina, evitando hosts normales duplicados durante
la actualización. Los argumentos y el directorio de esa apertura no se registran.

## Operación

Los comandos de consulta de red, preparación e instalación requieren consentimiento
explícito y lo rechazan antes de realizar la operación cuando falta.

1. Consultar el canal o seleccionar un paquete local mediante diálogo nativo.
2. Descargar hasta 1 GiB, o leer el paquete elegido, y comprobar su firma y versión.
3. Mostrar «Paquete verificado». Se conserva en memoria durante esta sesión.
4. El usuario elige instalar y confirma el reinicio. No existe aceptación implícita.
5. Reclamar la exclusión del gestor de instalaciones y detener el host supervisado.
   El mutex del runtime impide su reapertura durante el reemplazo. Se conservan los
   datos y el proceso independiente de Sound; solo se revoca su sesión temporal.
6. Ejecutar el instalador nativo y reiniciar Hub. Si falla, informar el error y
   permitir una nueva preparación; no afirmar instalación confirmada.

Las operaciones sobre Sound y la actualización propia no pueden instalar a la vez. Un
consentimiento de enlace pendiente impide el reemplazo. Windows puede solicitar elevación
según el formato y ubicación; deb/rpm delegan los permisos al instalador del sistema.
No se cambian políticas del sistema ni se omite el consentimiento de elevación.

La red limita el catálogo a 64 KiB, aplica timeout, cinco redirecciones y HTTPS. Solo
se permiten GitHub y sus hosts de entrega de activos; la URL editorial inicial de un
paquete debe pertenecer a las releases de Hub, sin credenciales, puerto alternativo
ni parámetros. Se exponen códigos de error, sin URLs de entrega privadas ni rutas.

## Límites

Una prueba con contenido adulterado no sustituye una actualización real firmada. En Windows y
macOS el reemplazo y el reinicio no se han recorrido en un escritorio real; los paquetes se
publican marcados como sin probar.
