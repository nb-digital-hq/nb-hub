import type { Frequency } from './ipc';
/** Una consulta tardía no revierte un estado más reciente de la misma autoridad. */
export function pickNewest(current: Frequency | null, next: Frequency): Frequency {
  return current &&
    current.revision.epoch === next.revision.epoch &&
    current.revision.sequence > next.revision.sequence
    ? current
    : next;
}
