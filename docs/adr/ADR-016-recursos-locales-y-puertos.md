# ADR-016: Modelos compartidos, respaldo ciego y puertos opcionales

> **Estado:** Aceptado.
> Alcance y evidencia: se conservan las notas de implementación y plataforma del acta.

Fecha: 2026-11-29. Estado: aceptado e implementado. No modifica las apps propietarias.

## Decisión

Separar `nb-models`, `nb-backup` y `nb-ports`, coordinados por `nb-service::infrastructure`.
El supervisor configura el perfil y administra por pipe privado. El IPC de consumidores
solo permite resolver modelos autorizados y pedir estimaciones por app. El servicio no
adquiere autoridad sobre reglas, bases, migraciones ni confirmaciones de otras apps.
Se fijan los contratos v1 y los puertos de exportación y restauración con los propietarios.

Modelos reutiliza el substrato de cache/verificación de distribución. Se añade una referencia
explícita de modelo, sin convertirla en un artefacto instalable ni aceptar apps desconocidas
en el catálogo de aplicaciones. Una clave editorial aceptada autentica el catálogo y sus
claves de artefacto; tamaño, SHA-256 y minisign verifican los bytes. No se incluye una clave
oficial inventada ni se ofrece un modelo por existir su nombre (Whisper, ONNX, TTS, embeddings).
La aplicación conserva validación de formato y runtime, con fallback independiente del hub.

El respaldo usa BIP-39 estándar (12/24 palabras), HKDF-SHA256 y XChaCha20-Poly1305 por bloques,
con manifiesto cifrado y terminador autenticado. No se inventa un cifrador ni un KDF propio.
La frase tiene entropía de máquina y confirmación explícita. El contenedor no requiere red
ni llavero para recuperarse con la frase. No se publican frases por CLI y Debug se redacciona.
La custodia es opcional y falla sin fallback inseguro. El formato no depende de SQLite:
solo el adaptador propietario crea snapshots/deltas e importa de forma transaccional.

Cloud y Turbo son puertos separados, con token anónimo local y estimación obligatoria antes
de encolar. No se añade HTTP remoto. Zero-Knowledge de almacenamiento y Zero-Retention de
procesamiento tienen límites distintos, documentados; no se certifica un proveedor ausente.

## Amenazas y respuesta

| Amenaza | Defensa implementada / límite |
| --- | --- |
| Sustitución del catálogo o editor | Firma Ed25519 de bytes exactos y clave fijada con consentimiento inicial |
| Replay/rollback o ID republicado | Revisión monotónica, conservación de IDs y rechazo de identidad alterada |
| Descarga truncada/alterada/redirección | Tamaño, SHA-256, minisign, rangos estrictos, sin redirects |
| Disco lleno o cancelación | Comprobación de espacio, parcial sin publicar, errores reales y pausa persistente |
| Retirada durante consumo | Lease temporal y exclusión de descarga; el consumidor conserva descriptor y renueva |
| Lectura/escritura de otras apps | Operaciones IPC restringidas; sin acceso a bases privadas; apps propietarias intactas |
| Filtración de frase/token | Custodia opcional en llavero, memoria zeroize en Rust, Debug redaccionado, sin argv/logs |
| Corrupción/truncado/reordenamiento de backup | AEAD por bloque con AAD/contador, manifiesto/hash/terminador y rechazo de bytes extra |
| Restauración destructiva | Destino nuevo, verificación completa previa, sin migrar ni sobrescribir bases |
| Llave errónea o pérdida del llavero | Rechazo autenticado; recuperación offline con BIP-39, nunca regeneración silenciosa |
| Subida o cobro sin consentimiento | Estimación ID y aprobación; la versión 1.0 no incluye conectores remotos |
| Servidor que retiene contenido | No hay conector remoto; la retención verificable es condición para conectar uno |
| Malware del mismo usuario/administrador | Fuera del aislamiento IPC; no se promete sandbox de sistema ni resistencia a memoria comprometida |

## Consecuencias

Ninguna app cambia sus interfaces hoy. El SDK compartido sigue sin dependencias de descargas,
AEAD o llavero: incorpora solo tipos y traits. Los contratos nuevos son aditivos; ante host
anterior o ausente las apps conservan su implementación local.

La UI agrupa recursos compartidos en una vista de primer nivel conservando la carcasa,
tokens y controles existentes. Progreso/errores quedan dentro del recurso y los avisos
operativos usan el toast global. La frase solo se muestra por acción explícita y se oculta
al confirmar/cerrar. No se añaden atajos visibles ni recursos Unicode decorativos.

Contratos: [modelos](../architecture/contracts/modelos-ia.md), [respaldos](../architecture/contracts/respaldos.md),
[Cloud/Turbo](../architecture/contracts/cloud-turbo.md).
