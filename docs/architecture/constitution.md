# Constitución del Hub

> **Estado:** Aceptado.

1. La app propietaria valida, compara revisión y persiste su dominio. El hub coordina interfaces.
2. No se leen bases o configuraciones privadas de otras apps ni se trasladan sus motores al hub.
3. Descubrir, instalar, autorizar y confirmar estado son hechos distintos.
4. Cada principal recibe permisos de operación/recurso; no se comparten claves privadas para simular integración.
5. Una capacidad ausente se declara ausente. Fixtures, propuestas y definiciones de CI no son producción comprobada.
6. Las operaciones autenticadas fallan cerradas; no se relajan firmas, hashes ni custodia ante un error.
7. La ventana es prescindible; salir cierra trabajos y servicio sin huérfanos.
8. Código, contratos, evidencia y límites de plataforma se actualizan juntos.

Estas reglas recogen las decisiones vigentes de [propiedad](capabilities.md) y los
[ADR](../adr/README.md). Cada capacidad nueva requiere su propia implementación y validación.
