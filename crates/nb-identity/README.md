# nb-identity

Estado: integrado en el servicio de Hub para adhesión; recorrido completo de ventanas
todavía en validación. La clave permanece en el servicio y nunca viaja al webview.

Custodia la identidad del consumidor local de Hub con Keyring 4.2 y su backend
nativo: Secret Service en Linux, Keychain en macOS y Credential Manager en Windows.
La API exige consentimiento antes de crear archivos o abrir el llavero. No contiene una
implementación de producción que guarde la clave privada en archivos de texto.

El directorio propio contiene únicamente referencia de instalación, clave pública y
bloqueo. Una referencia pendiente puede recuperarse tras una caída. Una clave confirmada
perdida, cambiada o dañada produce error y no se sustituye silenciosamente. En Unix las
operaciones se anclan al descriptor y rechazan enlaces, permisos abiertos y otros usuarios.

Los siete ensayos portables utilizan un almacén de prueba en memoria. Además pasó en
Linux el ensayo optativo del llavero real: crear, reabrir, eliminar únicamente su entrada
y rechazar la clave perdida sin reemplazo. Se ejecuta con
`cargo test --locked -p nb-identity -- --ignored --exact tests::llavero_nativo_conserva_identidad_y_rechaza_clave_eliminada`.
Requiere una sesión con llavero disponible y no forma parte de la suite portable.
No acredita la UI, el consentimiento de Sound ni la revocación persistente. Falta integrar
esos recorridos y comprobarlos por plataforma. La identidad tampoco es una clave
editorial ni una identidad de NB Mesh.

[Decisión](../../docs/adr/ADR-013-adhesion-persistente.md) y
punto de continuación.
