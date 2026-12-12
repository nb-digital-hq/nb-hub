# Segunda integración: NB Books

> **Estado:** Aplicable.

## Qué conecta

NB Books comparte su capacidad `backup.frequency` (frecuencia de copias automáticas) a través
del host local, además de la **distribución administrada**: el Hub detecta, abre, instala,
actualiza y quita una copia administrada de Books con las mismas garantías que la de Sound.

| Pieza | Dónde |
| --- | --- |
| Propietario `nb.books`, repositorio `nb-digital-hq/nb-books` y clave minisign propia (ID `00FDDCD238BDD33A`) | `crates/nb-distribution/src/apps.rs`, `distribution/books.pub` |
| Paquetes Linux x86_64 1.0.0 firmados (`.tar.gz` administrado, AppImage, `.deb` y `.rpm`) | `crates/nb-distribution/catalog.json` |
| Adhesión y enlace por app en `app-links.json` | `crates/nb-service/src/attachment.rs`, `apps/desktop/src-tauri/src/runtime.rs` |
| Contrato de frecuencia compartida `backup.frequency` v1 | [respaldos](../contracts/respaldos.md) |
| Catálogo firmado `hub-catalog.json` con cuatro formatos Linux | [catálogo remoto](../contracts/catalogo-remoto.md) |
| Contrato administrado `books_linux_v1` sobre el `.tar.gz` | [instalaciones](../contracts/instalaciones.md) |
| Órdenes de escritorio y CLI con `targetApp` / `--app nb.books` | `apps/desktop/src-tauri/src/distribution.rs`, `nbctl` |
| Detección de copias externas | `apps/desktop/src-tauri/src/runtime.rs`, `candidates` |

## Lo que hace Books

* Publica en cada versión `hub-catalog.json` y su `.sig`, firmados con su clave minisign,
  junto a los instaladores. Lo genera `pnpm procedencia --clave-hub` en NB Books.
* Una copia con la marca `.nb-hub-managed` junto a su ejecutable no busca ni instala
  actualizaciones por su cuenta, y su ventana de Ajustes dice que las gestiona el Hub.
* Su `.tar.gz` lleva dos ejecutables, `bin/nb-books` y `bin/nb-books-avx2`; el primero cede
  el proceso al segundo cuando el procesador tiene AVX2. El contrato admite los dos y el
  Hub reconoce como abierto cualquiera de ellos.
* Al conectarse mediante el host local (`backup.frequency`), NB Books solicita consentimiento
  interactivo en su ventana, recuerda la autorización en su almacén local y permite consultar o
  cambiar la frecuencia (`0`, `1`, `7`, `30` días) desde ambos programas de forma transaccional.

## Límites

La clave minisign de Books es suya y distinta del anclaje editorial de NB Hub: la firma de un propietario no
autentica el catálogo de otro (ADR-011). El catálogo incorporado fija los cuatro paquetes Linux de la versión 1.0.0
con su tamaño, SHA-256 y firma; la instalación en un clic usa el `.tar.gz` con el contrato `books_linux_v1`.

El contrato administrado existe solo en Linux x86_64, como el de Sound. Los datos, la
biblioteca, las migraciones y las preferencias siguen siendo de Books: el Hub no los
lee ni los toca más allá de la capacidad declarada (`backup.frequency`). Quitar la copia
administrada no borra la biblioteca.
