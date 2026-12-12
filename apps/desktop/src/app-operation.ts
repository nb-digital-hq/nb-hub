import type { AppId, DistributionView } from './ipc';
/** Fallo asociado a una sola app para no contaminar otras tarjetas. */
export interface AppProblem {
  text: string;
  code: string | null;
  source: 'status' | 'action';
}
/** Clase de trabajo anunciada por el supervisor de distribución. */
export type JobKind = NonNullable<DistributionView['job']>['kind'];
/** Durante exclusión global no llegan metadatos: conservar la última instantánea propia. */
export function mergeDistribution(
  previous: DistributionView | null,
  next: DistributionView
): DistributionView {
  return next.busy
    ? {
        ...next,
        offer: previous?.offer ?? null,
        prepared: previous?.prepared ?? null,
        package: previous?.package ?? null,
        installation: previous?.installation ?? null,
        metadata: previous?.metadata ?? null,
        updateAvailable: previous?.updateAvailable ?? false
      }
    : next;
}
/** Asocia progreso únicamente a la app dueña del trabajo anunciado. */
export function ownJob(id: AppId, status: DistributionView | null, local: JobKind | null) {
  return status?.job?.targetApp === id
    ? status.job
    : local
      ? { kind: local, targetApp: id, progress: null }
      : null;
}
/** Acota bytes y porcentaje mientras distingue recepción de verificación posterior. */
export function downloadProgress(bytes: number, total: number) {
  const downloaded = Math.max(0, Number.isFinite(bytes) ? bytes : 0);
  const size = Math.max(0, Number.isFinite(total) ? total : 0);
  return {
    bytes: downloaded,
    total: size,
    percent: size > 0 ? Math.min(100, Math.floor((downloaded / size) * 100)) : null
  };
}
