# nb-mesh

Dominio de identidad, confianza y transporte local de NB Mesh. Independiente de las claves
de adhesión local (`nb-identity`) y de las editoriales (`nb-distribution`). Implementa TLS
1.3 con prueba de posesión Ed25519, invitaciones QR/manual de un uso, comparación de código
ligado al canal, autorización bilateral y revocación persistente.

La red se habilita explícitamente. La identidad normal usa el llavero del sistema; nunca
un archivo plano alternativo. El modo en memoria es explícito, conserva la identidad al
apagar/encender la red dentro del mismo proceso y la pierde al salir. El registro propio
solo guarda referencias, claves públicas/huellas y confianza por dispositivo/ámbito.

El ámbito implementado es `nb.hub / mesh.presence`. No transporta datos ni comandos de
las apps propietarias. El host privado administra Mesh; sus consumidores solo reciben
lectura por par y credenciales locales distintas, sin claves privadas del dispositivo.

[Contrato](../../docs/architecture/contracts/mesh.md), [ADR y amenazas](../../docs/adr/ADR-015-mesh-minimo.md)
y validación. Comprobado en Linux; en Windows, macOS y teléfono físico se compila y prueba
en CI, sin recorrido en dispositivo real.
