# CI/CD

> **Estado:** Aplicable.

Los workflows separan verificación de código, documentación y distribución. La matriz describe
Linux/Windows/macOS; solo una ejecución terminada demuestra su resultado. Un fallo de cuota,
permisos o infraestructura no se documenta como fallo de una prueba que nunca llegó a ejecutarse.

El job documental ejecuta el guardián de forma autónoma sin dependencias externas. La copia
versionada del catálogo SVG lleva hashes de sincronización; la comparación con el catálogo
maestro es adicional. La firma de paquetes usa la custodia editorial configurada en el
repositorio oficial.
