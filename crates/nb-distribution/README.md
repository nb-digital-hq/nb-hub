# nb-distribution

Preparación de paquetes, catálogos autenticados e instalaciones por usuario, separados
del host IPC. No abre datos del propietario ni modifica instalaciones externas.

El índice incluido fija los siete paquetes firmados de Sound 2.1.1 y los siete de 2.1.3,
con tamaños, hashes, firmas y clave pública. Books figura sin release disponible.
`verify_sound_catalog` autentica metadatos remotos con el anclaje de Sound; en Linux,
`MetadataStore` conserva emisión/versión, pruebas históricas y ofertas vigentes. La red
requiere invocar explícitamente `Downloader::sound_catalog`. Ver
[catálogo remoto](../../docs/architecture/contracts/catalogo-remoto.md),
[contrato de preparación](../../docs/architecture/contracts/distribucion.md),
[decisión](../../docs/adr/ADR-008-preparacion-de-paquetes.md) y
validación.

`Downloader::prepare` usa red explícita y un token de cancelación. El cache devuelve
`Absent`, `Partial`, `Ready` o `Corrupt`; `Ready` exige releer y verificar el archivo.
Las operaciones de disco/verificación son síncronas y deben ejecutarse en un trabajador
al integrar esta biblioteca con una UI. Sus consumidores son `nbctl` y el escritorio Tauri.
Los errores no incluyen rutas, URLs firmadas ni respuestas HTTP del servidor.

`InstallationStore` admite únicamente el tar Linux x86_64 con contrato `sound_linux_v1`:
extrae con límites, verifica el árbol, coordina el bloqueo de uso y recupera su diario.
`PreparationStore` conserva el ID/hash autorizado durante una descarga pausada, aunque
cambie la oferta. La evidencia histórica permite continuar sin convertirla en novedad.
Ver [instalaciones](../../docs/architecture/contracts/instalaciones.md) y
validación. Otros formatos conservan únicamente
la preparación; la biblioteca no ejecuta apps ni migra sus datos.
