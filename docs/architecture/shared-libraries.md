# Distribución reproducible de bibliotecas compartidas

> **Estado:** Aplicable.

Exportador y verificador implementados; NB Sound, NB Books y NB SelfCare consumen el mismo
bundle `nb-shared`.

## Problema resuelto

Un proyecto de la suite debe poder compilar desde su propio clon. Una dependencia Rust a
`../NB Hub` solo funciona en la máquina donde existen ambas carpetas. Hasta publicar
las bibliotecas en un registro o repositorio accesible, se generan exportaciones fijadas
por contenido dentro del consumidor. La fuente canónica permanece en Hub.

No se exporta código de dominio de las apps ni se mantiene una copia editable. Cada cambio
se hace en la fuente canónica, se verifica y se genera una nueva exportación explícita.

## Contenido y comandos

El exportador incluye solo `nb-protocol` y `nb-capability`: manifiestos, fuentes de `src`,
workspace mínimo en miembros, licencia Apache, documentación de procedencia, verificador,
atributos LF, configuración propia de rustfmt y manifiesto de hashes. No incluye servicio, CLI, ensayos, datos, claves ni
artefactos compilados. Las declaraciones de dependencias del workspace se conservan para
resolver las herencias de los manifiestos, incluidas las de desarrollo; no implican incluir
el código de otros paquetes locales.

Desde Hub, sobre una carpeta de destino **que aún no exista** y con padre existente:

```bash
node scripts/shared-export.mjs --output <destino>
node scripts/shared-export.mjs --check <destino>
node <destino>/verify.mjs
```

Los signos `<...>` indican un parámetro de ruta. No se ejecutan literalmente. El exportador
rechaza un destino existente; actualizar un consumidor exige generar/revisar un bundle nuevo,
no sobrescribirlo a ciegas. Sus dependencias resueltas quedan en el Cargo.lock del consumidor.

El verificador viaja dentro del bundle y no importa módulos de Hub. Se puede ejecutar
desde cualquier carpeta. Comprueba inventario, hashes y `bundle_id`, rechaza symlinks y
archivos inesperados. Cargo.lock y target de desarrollo en la raíz del bundle se excluyen
del sello porque son salidas generadas, no la fuente fijada. Los symlinks de la fuente sí
se rechazan, incluso si apuntan a un archivo con el contenido correcto.

## Reproducibilidad y alcance de confianza

Las rutas se ordenan sin depender del locale; los textos se exportan con LF y el bundle
incluye `.gitattributes` para preservar esos bytes al clonar en Windows. No hay fecha,
directorio de máquina ni número aleatorio dentro del inventario exportado.

`bundle_id` es SHA-256 del inventario canónico de archivos/hashes. El manifiesto no se
incluye en su propio hash. La verificación local detecta deriva y corrupción; no autentica
al autor de un bundle que alguien haya modificado y resellado. `--check` añade la comparación
con la fuente canónica de Hub y rechaza ese caso. Ninguna sustituye una firma de
publicación ni la revisión del cambio de dependencia.

No se crea un remoto ni se publica un paquete como efecto de ejecutar el exportador.

## Sound

La incorporación se decidió en el ADR-013. Su contrato exige revisar las
actualizaciones desde la fuente canónica, sin editar manualmente el bundle sellado.

## Consumidor Sound

El bundle de la release 2.1.1 es `9083d8dfcc390afc07b3d9686dfedcd64d6b7b58434f7cc484a8488ce0a34364`.
La fuente de Sound para 2.1.3 incorpora
`1829f2ce6a7c72ed407e58ae142e75556eb5e9c9c0dacfdedf340e3b475caea5`, con renovación
privada y compatibilidad con clientes anteriores. Se comprobó contra la fuente canónica;
la publicación y el recorrido prolongado se registran en sesiones.
Sound lo incluye dentro de su clon y ejecuta el verificador desde sus guardianes.
La configuración de formato viaja dentro de la exportación para que un `cargo fmt --all`
del consumidor no aplique su edición Rust a las bibliotecas. La integridad se comprobó
antes y después de ese comando. No requiere un checkout vecino para compilar o verificar.

Las dependencias locales también declaran versión exacta. La ruta fija el origen; la
versión evita comodines implícitos y cumple la política cargo-deny del consumidor.
