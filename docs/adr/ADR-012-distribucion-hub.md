# ADR-012: distribución independiente de Hub

> **Estado:** Aceptado.
> Alcance y evidencia: se conservan las notas de implementación y plataforma del acta.

Fecha: 2026-11-12. Estado: paquetes y validación en implementación; Se eligió
GitHub Actions Secrets para custodiar la clave editorial independiente.

## Decisión original de implementación (2026-11-12)

Se conserva privado el repositorio histórico personal (migrado al destino canónico). Publicar paquetes dentro de sus Releases
no cambia la visibilidad del repositorio ni constituye distribución pública anónima.
Hub utiliza una clave editorial propia; la de Sound no obtiene autoridad sobre él.
Se prepara firma Tauri/minisign de paquetes y de un inventario que fija versión, commit,
tamaños y hashes. La custodia de la clave se decide antes de crear un anclaje de producción.

Tauri empaqueta `nb-service` y `nbctl` como binarios vecinos del ejecutable. El primero
conserva el arranque privado supervisado y no se instala como servicio del sistema.
El CLI permite verificar ese mismo host empaquetado. Ninguno requiere buscar ejecutables
en PATH, compartir credenciales ni conceder privilegios permanentes.

La configuración de distribución es un overlay explícito: la verificación habitual y
la vista previa no dependen de que existan sidecars de release. Los tres binarios se
compilan desde el mismo commit y con sus lockfiles. El frontend se incorpora al ejecutable.

Se preparan formatos Linux x86_64 (deb, rpm, AppImage y tar), Windows x86_64 (NSIS y MSI)
y macOS ARM64 (app.tar.gz y DMG). Compilar un paquete no acredita instalarlo ni usar su UI.
Los recorridos nativos y los límites se registran por separado. El tar Linux conserva sus
dependencias de sistema; no se anuncia autosuficiente en una distribución limpia.

## Publicación y confianza

Un candidato exige verificación previa, inspección de sus binarios/recursos y prueba
del consumidor contra el servicio que contiene. Una release se crea como borrador tras
completar todos los jobs; un candidato fallido no se publica. El inventario firmado es
inmutable y no contiene rutas locales ni secretos. El verificador fija el anclaje de
Hub; una clave incluida en una descarga no concede confianza.

La firma editorial autentica archivos. No sustituye Authenticode, Developer ID ni la
notarización de Apple. No se contratan certificados ni se configura autofirma del SO
como si fuera una identidad certificada. La primera entrega no incorpora actualización
automática del propio Hub: exige coordinación del supervisor, recuperación y una
decisión independiente sobre su autoridad de actualización.

## Fuentes técnicas consultadas

- [Sidecars de Tauri](https://v2.tauri.app/develop/sidecar/): sufijo por target y empaquetado.
- [Configuración de Tauri](https://v2.tauri.app/reference/config/): overlay, externalBin,
  recursos, mainBinaryName y formatos nativos.
- CLI instalado y schema de `@tauri-apps/cli`, fijados en el lockfile del escritorio.

## Llave editorial

NB Hub firma con la llave editorial común de la suite, custodiada en el secreto
`HUB_SIGNING_PRIVATE_KEY`. Su huella SHA-256 pública es
`0f24d3575448d3a28f2c177892fd6c745269439eb5a15bbf7ddbb42800782803`. El verificador y Tauri
conservan un solo anclaje vigente y no aceptan firmas antiguas. Producto, repositorio y
metadatos firmados delimitan cada artefacto; NB Mesh y la adhesión local conservan sus propias
identidades.
