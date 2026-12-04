# ADR-008: preparación verificada antes de modificar instalaciones

> **Estado:** Aceptado.
> Alcance y evidencia: se conservan las notas de implementación y plataforma del acta.

Fecha: 2026-11-12. Estado: aceptado. La instalación se decide en ADR-010.

## Evidencia

Sound publica 2.1.1 con paquetes para Linux x86_64, Windows x86_64 y macOS aarch64.
Se comprobaron los nombres/tamaños/hashes de la release y las firmas disponibles. Siete
artefactos tienen firma separada: tar Linux, AppImage, deb, rpm, NSIS, MSI y tar de la app
macOS. El DMG publicado no tiene `.sig` separado; no se anuncia como preparable.
Cada app aporta sus propias URLs, firmas y claves; no se inventan para una app que no las
publica.

Sound conserva su actualizador, con consentimiento de red propio y tratamiento de paquetes
del sistema. Su clave y las firmas de archivos no autentican automáticamente los campos de
un catálogo nuevo. Elegir un binario tampoco acredita una instalación oficial.

## Decisión

Crear `nb-distribution`, sin dependencia del host IPC ni de bases propietarias. Primer
consumidor: `nbctl packages`. Un índice incorporado fija versiones y bytes concretos; no se
crea una clave de firma de producción ni se accede a secretos de los proyectos.
Los contenidos se descargan por petición explícita, se pausan/reanudan, verifican y publican
en un cache privado sin ejecutar nada. La política y estados están en el
[contrato](../architecture/contracts/distribucion.md).

Esto permite probar la frontera de red, integridad, interrupción y concurrencia antes de
introducir elevación de privilegios o competir con los actualizadores existentes.
El coste temporal es actualizar el índice mediante código hasta tener catálogo firmado.
No se presenta como terminada la instalación en un clic.

## Siguiente frontera

| Formato | Autoridad y condición antes de instalar |
| --- | --- |
| deb/rpm | Gestor de paquetes del SO; delegación explícita, permisos y bloqueo de operación |
| AppImage | Resolver autoridad única con el actualizador propio de Sound; comprobar dependencias reales del portátil |
| NSIS/MSI | Instalador/plataforma y elevación; coordinación con la actualización de Sound y pruebas Windows |
| app tar/DMG | Integración y firma de plataforma, activación/atributos y pruebas macOS; el DMG requiere autenticación del artefacto |
| tar Linux | Contiene binarios y recursos, pero no demuestra dependencias resueltas; no extraerlo como sustituto de un instalador autocontenido |

La futura elevación debe verificar el descriptor de lectura que realmente consumirá el
instalador; no basta un recibo o una ruta verificados antes desde otro proceso.
Además: registro de instalaciones verificadas, diario durable de operaciones, recuperación
ante interrupción, conservación de datos y compatibilidad de migraciones al volver de versión.
La extracción deberá rechazar rutas y enlaces peligrosos. Cuando se necesite un adaptador
para coordinar el actualizador, se cambiará la app con sus pruebas y release correspondiente.
