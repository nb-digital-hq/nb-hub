# Mapa del sistema

> **Estado:** Implementado.

```mermaid
flowchart LR
 UI[Svelte / webview] --> Supervisor[Tauri residente]
 Supervisor -->|pipe privado| Host[nb-service]
 Host -->|IPC autorizado| Owner[App propietaria]
 Host --> Mesh[nb-mesh]
 Host --> Models[nb-models]
 Host --> Backup[nb-backup]
 Host --> Ports[nb-ports desconectados]
 Supervisor --> Distribution[nb-distribution]
```

Cerrar el webview no destruye el supervisor cuando existe bandeja utilizable. Las consultas
consumidoras no reciben el pipe administrativo. La evolución y responsabilidades detalladas
se conservan en [arquitectura original](capabilities.md); la [guía del código](../developer/code-structure.md)
identifica las rutas actuales sin atribuir implementaciones futuras.
