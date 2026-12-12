# Estructura del código

> **Estado:** Implementado.

| Ruta | Responsabilidad |
| --- | --- |
| crates/nb-protocol | Framing, mensajes, permisos y DTO compartidos |
| crates/nb-capability | Recursos y puertos que ejecuta el propietario |
| crates/nb-service | Host residente, autorización y coordinación de dominios |
| crates/nbctl | Consumidor y ensayos por interfaces explícitas |
| crates/nb-distribution | Catálogos, cache e instalaciones autenticadas |
| crates/nb-identity | Adhesión local y custodia de su identidad |
| crates/nb-mesh | Nodo local con identidad separada y revocación |
| crates/nb-models | Catálogo firmado, referencias y leases de modelos |
| crates/nb-backup | BIP-39 y contenedor ciego autenticado |
| crates/nb-ports | Estimaciones y puertos remotos desconectados |
| apps/desktop/src-tauri | Supervisor nativo, descubrimiento y puente Tauri |
| apps/desktop/src | Vistas Svelte, preferencias y consumidores del puente |

Los [contratos IPC](../architecture/ipc-contracts.md) delimitan dependencias. El SDK exportado
solo incluye protocol/capability: no arrastra el motor de descarga, llavero o dominio de las apps.
