import type { MeshScope } from './mesh';
/** Única capacidad Mesh implementada; no habilita datos de apps propietarias. */
export const presenceScope: MeshScope = { app: 'nb.hub', capability: 'mesh.presence' };
/** Explica fallos Mesh sin revelar invitaciones, huellas recibidas o entradas privadas. */
export const meshError = (error: unknown): string =>
  ({
    MESH_KEYSTORE_UNAVAILABLE: 'No se pudo abrir el llavero del sistema. Mesh sigue desactivado.',
    MESH_IDENTITY_CHANGED: 'La identidad del dispositivo cambió. No se conectó.',
    MESH_INVITATION_EXPIRED: 'La invitación ha caducado. Crea una nueva.',
    MESH_INVITATION_INVALID: 'La invitación ya se usó o no es válida.',
    MESH_REVOKED: 'El vínculo fue revocado. No se restableció la conexión.',
    MESH_REJECTED: 'Vinculación rechazada.',
    MESH_UNTRUSTED: 'El dispositivo no está autorizado.',
    MESH_SCOPE_UNAVAILABLE: 'Esa función todavía no está disponible en Mesh.',
    MESH_BUSY: 'Mesh está ocupado. Espera e inténtalo de nuevo.',
    MESH_ALREADY_CONNECTED: 'El dispositivo ya está conectado.',
    MESH_STATE_UNSAFE: 'No se pudo abrir de forma segura el almacén de Mesh.',
    MESH_STATE_INVALID: 'No se pudo leer la identidad o confianza guardada de Mesh.',
    MESH_STORAGE_FAILED: 'No se pudo conservar el cambio. Comprueba el almacenamiento.',
    MESH_NOT_ACTIVE: 'Activa Mesh antes de vincular un dispositivo.',
    MESH_INVALID_INPUT: 'Revisa la dirección y la invitación del dispositivo.',
    MESH_NETWORK_FAILED: 'No se pudo mantener la conexión. Revisa la red y vuelve a intentarlo.',
    MESH_LIMIT: 'Se alcanzó el límite de conexiones o dispositivos de Mesh.'
  })[String(error)] ?? 'No se pudo completar la operación de Mesh. Vuelve a intentarlo.';
