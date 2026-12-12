import { invoke } from '@tauri-apps/api/core';
/** Puerto fijo del nodo (`nb_mesh::PREFERRED_PORT`): se autoriza una vez en el cortafuegos. */
export const PUERTO_MESH = 47830;
/** Permiso limitado a una app y capacidad del dispositivo. */
export interface MeshScope {
  app: string;
  capability: string;
}
/** Confianza, revocación y actividad confirmadas del par conocido. */
export interface MeshPeer {
  id: string;
  label: string;
  address: string;
  scopes: MeshScope[];
  revoked: boolean;
  online: boolean;
  lastActivity: number | null;
  error: string | null;
}
/** Intento temporal pendiente de comparación y aprobación bilateral. */
export interface MeshPending {
  id: string;
  peerId: string;
  label: string;
  code: string;
  expiresAt: number;
  approved: boolean;
}
/** Estado real de red local, descubrimiento y vínculos sin claves privadas. */
export interface MeshStatus {
  active: boolean;
  identity: string | null;
  ephemeral: boolean;
  listenAddress: string | null;
  interfaces: string[];
  discoveryActive: boolean;
  discovered: { id: string; label: string; address: string }[];
  peers: MeshPeer[];
  pending: MeshPending[];
  invitationExpiresAt: number | null;
  revision: number;
  notice: string | null;
}
/** Invitación efímera de un uso que solo debe mostrarse por acción explícita. */
export interface MeshInvitation {
  type: 'invitation';
  id: string;
  uri: string;
  qr_svg: string;
  expires_at: number;
}
/** Operación privada del nodo; el descubrimiento no concede confianza. */
export type MeshCommand =
  | { op: 'status' | 'stop' | 'cancel_invitation' }
  | {
      op: 'start';
      listen_ip: string;
      port: number;
      label: string;
      discovery: boolean;
      ephemeral: boolean;
    }
  | { op: 'create_invitation'; ttl_seconds: number }
  | { op: 'join'; uri: string }
  | { op: 'confirm'; pair_id: string; code: string; accept: boolean; scopes: MeshScope[] }
  | { op: 'reconnect' | 'revoke'; peer_id: string; address?: string };
/** Resultados tipados que distinguen invitación, estado y rechazo. */
export type MeshReply =
  | (MeshStatus & { type: 'status' })
  | MeshInvitation
  | { type: 'ack' }
  | { type: 'error'; code: string };
/** Invoca el host real y convierte su rechazo estable en fallo de la operación. */
export async function meshCommand(
  command: MeshCommand
): Promise<Exclude<MeshReply, { type: 'error' }>> {
  const result = await invoke<MeshReply>('mesh_command', { command });
  if (result.type === 'error') throw result.code;
  return result;
}
export { presenceScope, meshError } from './mesh-status';
