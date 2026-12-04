# NB Hub: documentación

> **Estado:** Aplicable.

Entrada de la documentación de producto, ingeniería y auditoría de **NB Hub 1.0.0**.

| Sección | Propósito | Entrada |
| --- | --- | --- |
| user | Uso real del escritorio | [Primeros pasos](user/getting-started.md) |
| institution | Frontera institucional | [Relación](institution/README.md) |
| architecture | Responsabilidades y contratos | [Arquitectura](architecture/README.md) |
| adr | Decisiones trazables | [Índice](adr/README.md) |
| developer | Construcción y contribución | [Desarrollo](developer/README.md) |
| audit | Evidencia y límites comprobados | [Auditoría](audit/README.md) |
| design | Identidad y convenciones | [Diseño](design/README.md) |
| legal | Licencias, marca y datos | [Legal](legal/README.md) |
| assets | Recursos y capturas originales | [Identidad](assets/branding/README.md) |

## Estados

**Implementado** identifica código o evidencia existente, con límites de plataforma explícitos.
**Aceptado** identifica una decisión vigente; no convierte un requisito futuro en implementación.
**Aplicable** identifica una guía o norma. Todas las páginas de docs declaran uno de esos estados
al comienzo. Las actas históricas conservan fechas y alcances comprobados.

Cada hecho tiene un documento propietario. Los índices enlazan contratos y evidencias sin
copiarlos. La referencia de API se extrae del código mediante Rustdoc; las guías son contenido
revisado, no páginas duplicadas generadas por plantilla. La documentación técnica está en
español y la entrada raíz bilingüe enlaza a `README.md` y `README.es.md`.
