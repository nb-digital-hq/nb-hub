import { invoke } from '@tauri-apps/api/core';
/** Fila de artefacto con progreso y verificación, sin prometer inferencia. */
export interface ModelRow {
  id: string;
  name: string;
  runtime: string;
  bytes: number;
  sha256: string;
  requiredBy: string[];
  license: string;
  state: string;
  downloaded: number;
  error: string | null;
}
/** Parámetros locales que deben conservarse al aceptar una estimación. */
export interface EstimateInput {
  app: string;
  service: 'cloud' | 'turbo';
  bytes: number;
  local_free_bytes: number;
}
/** Estimación de bytes/tramo sin precio, saldo ni servidor supuestos. */
export interface Estimate {
  schema: number;
  id: string;
  app: string;
  service: 'cloud' | 'turbo';
  bytes: number;
  fixedGbTier: number | null;
  offloadRecommended: boolean;
  remoteConfigured: boolean;
}
/** Instantánea de recursos compartidos que separa custodia, memoria de sesión y pendientes locales. */
export interface InfraState {
  type: 'state';
  models: {
    models: ModelRow[];
    usedBytes: number;
    freeBytes: number;
    catalogRevision: number;
    publisher: string | null;
  };
  backup: {
    job: {
      id: string;
      state: string;
      manifest: { app: string; bytes: number; sha256: string; kind: string } | null;
      error: string | null;
    } | null;
    ready: boolean;
    pendingConfirmation: boolean;
    persisted: boolean;
  };
  ports: {
    remoteConfigured: boolean;
    tokenPresent: boolean;
    tokenPersisted: boolean;
    jobs: { id: string; estimate: Estimate; state: string }[];
  };
}
/** Respuestas tipadas del host; la frase aparece solo en revelado explícito. */
export type InfraReply =
  | InfraState
  | { type: 'backup_started'; id: string }
  | { type: 'ack' }
  | { type: 'seed'; phrase: string; words: number }
  | { type: 'key'; state: InfraState['backup'] }
  | { type: 'backup'; manifest: { app: string; bytes: number; sha256: string; kind: string } }
  | { type: 'estimate'; estimate: Estimate }
  | { type: 'error'; code: string };
/** Administración de recursos compartidos enviada al canal privado del supervisor. */
export type InfraCommand =
  | {
      op:
        | 'status'
        | 'backup_reveal'
        | 'backup_load'
        | 'backup_forget'
        | 'backup_lock'
        | 'ports_forget'
        | 'ports_load';
    }
  | { op: 'models_import'; body: string; signature: string; publisher: string; consent: boolean }
  | { op: 'models_prepare'; id: string; development_loopback?: boolean }
  | { op: 'models_pause' | 'models_remove' | 'dequeue' | 'execute'; id: string }
  | { op: 'backup_generate'; words: number }
  | { op: 'backup_import'; phrase: string }
  | { op: 'backup_confirm'; phrase: string; store: boolean }
  | { op: 'backup_create'; source: string; destination: string; app: string }
  | { op: 'backup_verify'; source: string }
  | { op: 'backup_restore'; source: string; destination: string }
  | { op: 'ports_token'; token: string; persist: boolean }
  | { op: 'estimate'; input: EstimateInput }
  | { op: 'enqueue'; input: EstimateInput; estimate_id: string; consent: boolean };
/** Despacha la operación y rechaza códigos de dominio sin registrar sus secretos. */
export async function infra(command: InfraCommand) {
  const r = await invoke<InfraReply>('infrastructure_command', { command });
  if (r.type === 'error') throw r.code;
  return r;
}
/** Abre selección nativa de recursos bajo acción explícita del usuario. */
export const pick = (kind: string) => invoke<string | null>('infrastructure_pick', { kind });
/** Lee un sobre firmado acotado; aceptar la clave editorial es un paso posterior. */
export const readCatalog = (path: string) =>
  invoke<{ body: string; signature: string; publisher: string }>('infrastructure_catalog', {
    path
  });
