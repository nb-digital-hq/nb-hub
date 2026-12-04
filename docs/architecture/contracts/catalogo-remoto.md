# Catálogo remoto de una aplicación

> **Estado:** Aplicable.

Implementado y comprobado en Linux con los catálogos editoriales de NB Sound, NB Books y
NB SelfCare.
Decisión: [ADR-011](../../adr/ADR-011-catalogos-por-propietario.md).

## Mensaje firmado

`hub-catalog.json` es UTF-8, máximo 64 KiB, y su `.sig` es la firma Tauri/minisign
codificada en base64, máximo 4096 bytes. Se verifican los bytes originales antes de parsear.
Esquema 1, sin campos desconocidos:

| Campo | Contrato |
| --- | --- |
| `schema` | Entero 1 |
| `owner` | `nb.sound` o `nb.books` |
| `repository` | `nb-digital-hq/nb-sound` o `nb-digital-hq/nb-books`, según el propietario |
| `version` | SemVer estable de los siete artefactos, igual al tag sin `v` |
| `issued_at` | Segundos Unix; no más de cinco minutos en el futuro |
| `expires_at` | Posterior a la emisión, no más de 30 días después |
| `artifacts` | Los formatos firmados conocidos de esa versión: siete de Sound, cuatro Linux de Books |

El productor emite por 14 días. Cada artefacto conserva los campos del índice incorporado:
ID con versión, propietario, repositorio, tag/nombre, plataforma, arquitectura, formato,
tamaño, SHA-256, firma, clave pública y contrato administrado opcional. No contiene URLs
arbitrarias ni capacidades. Se permiten únicamente los formatos ya revisados, una clave
igual al anclaje del propietario y metadatos mutuamente coherentes. Solo el tar Linux x86_64
Sound 1.0.0 o posterior (publicado en `nb-digital-hq/nb-sound`) admite `sound_linux_v1`, y solo el de Books 1.0.0 o posterior admite
`books_linux_v1`; otros formatos no reciben contrato. La clave de Sound sale del índice
incorporado y la de Books de `distribution/books.pub`: la firma de uno no autentica el
catálogo del otro, y cada propietario tiene su almacén de evidencia y su protección contra
rollback por separado.

Un ID aceptado no puede cambiar sus bytes ni su significado en una consulta posterior.
Una firma nueva puede autenticar los mismos bytes. Los catálogos repetidos son idempotentes;
una emisión menor, la misma emisión con otro cuerpo o una versión menor se rechazan.

## Consulta y persistencia

La consulta usa rutas GitHub fijadas del propietario, HTTPS, destinos/redirecciones
permitidos y cuerpos acotados. Solicita JSON y firma; una mezcla durante publicación no
se acepta si no verifica. Un fallo conserva el último estado confirmado e informa que
no se pudo comprobar la actualización. No afirma que la app esté al día.

El estado se guarda en datos privados del Hub, separado del cache descartable y de
las apps. Cuerpos inmutables por SHA-256, firma y un índice reemplazado atómicamente tras
sincronizar forman el commit. La emisión máxima y el cuerpo vigente se confirman juntos.
Un índice/cuerpo dañado se rechaza; no reinicia el máximo ni degrada confianza automáticamente.

Una prueba histórica auténtica permite verificar una instalación, aunque haya caducado.
La oferta requiere frescura; después de aceptar un catálogo remoto no se vuelve a ofrecer
una versión incorporada anterior al expirar o fallar la red. El usuario conserva sus binarios.
La composición carga los artefactos requeridos por registros activos/diarios y el catálogo
vigente, sin promover todos los históricos a ofertas de actualización.

El índice admite hasta 1024 cuerpos históricos referenciados y 7168 identidades de
artefacto; el índice ocupa como máximo 4 MiB y el diario 8 MiB más 4096 bytes. Cada carga
admite hasta 16 referencias activas/de recuperación. Superar un límite se rechaza antes
de publicar archivos nuevos y conserva el índice confirmado. Una renovación de la misma
versión retira solo cuerpos que ya no estén referenciados. No se purgan versiones previas
automáticamente para hacer espacio.

Un bloqueo exclusivo del SO serializa procesos. Las rutas se anclan al descriptor privado
con `NOFOLLOW`; se rechazan enlaces y archivos no privados. El diario permite retirar
escrituras no confirmadas o terminar la limpieza después del commit. Los bytes se vuelven
a autenticar al cargarlos. Perder el índice de un almacén con evidencias no inicia uno vacío.

## Consumidores y plataformas

En Linux, `nbctl catalogs refresh <raíz>` consulta y acepta el catálogo;
`status <raíz>` carga el estado sin red; `accept <raíz> <json> <firma>` acepta una prueba
local con las mismas reglas. `verify <json> <firma>` verifica firma y frescura sin persistir.
Ningún comando admite una clave proporcionada por el usuario. `--metadata-root <raíz>`
compone esos metadatos en los comandos `packages` e `installations`.

La ventana ofrece «Buscar actualizaciones» para Sound. Un fallo conserva el catálogo
confirmado y muestra el error; no afirma que Sound esté al día. Los trabajadores preservan
el progreso y no bloquean la ventana con verificación/disco. La preparación pendiente
guarda ID/hash y permite continuar la versión aprobada tras reiniciar, sin promover un
artefacto histórico a oferta vigente.

El verificador es portable; la persistencia y la acción de consulta del escritorio se
habilitan únicamente en Linux. Windows/macOS mantienen el catálogo incorporado y no
anuncian esa acción operativa. La firma y distribución de NB Hub tienen su propio
[contrato](distribucion-hub.md).
