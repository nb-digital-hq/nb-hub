import type { AppId, Overview, DistributionView } from './ipc';
/** Identidades de las seis aplicaciones; incluir una app no anuncia soporte de escritorio. */
export type CatalogId = AppId | 'nb.capital' | 'nb.vault' | 'nb.memory';
/** Inventario declarativo con logos oficiales y distinción explícita de próximas. */
export const APPS = [
  { id: 'nb.sound', name: 'NB Sound', category: 'Música', icon: '/icons/NB_Sound.svg' },
  { id: 'nb.books', name: 'NB Books', category: 'Lectura', icon: '/icons/NB_Books.svg' },
  {
    id: 'nb.selfcare',
    name: 'NB SelfCare',
    category: 'Autocuidado',
    icon: '/icons/NB_SelfCare.svg'
  },
  {
    id: 'nb.capital',
    name: 'NB Capital',
    category: 'Finanzas personales',
    icon: '/icons/NB_Capital.svg'
  },
  { id: 'nb.vault', name: 'NB Vault', category: 'Documentos', icon: '/icons/NB_Vault.svg' },
  { id: 'nb.memory', name: 'NB Memory', category: 'Recuerdos', icon: '/icons/NB_Memory.svg' }
] as const;
/** Ficha del inventario; su disponibilidad se obtiene del estado nativo real. */
export type CatalogApp = (typeof APPS)[number];
/** Acota acciones de distribución a apps con contrato de escritorio implementado. */
export function isManagedApp(id: CatalogId): id is AppId {
  return id === 'nb.sound' || id === 'nb.books' || id === 'nb.selfcare';
}
/** Estado visible que separa instalación, detección, disponibilidad y futura publicación. */
export type AppState =
  | 'checking'
  | 'managed'
  | 'linked'
  | 'detected'
  | 'missing'
  | 'installable'
  | 'unavailable'
  | 'upcoming'
  | 'corrupt';
/** Deriva la etiqueta desde evidencia real sin convertir detección en autorización. */
export function appState(
  id: CatalogId,
  overview: Overview | null,
  distribution: DistributionView | null
): AppState {
  if (!isManagedApp(id)) return 'upcoming';
  if (!overview || !overview.discovery.ready) return 'checking';
  const app = overview.apps.find((app) => app.id === id);
  if (distribution?.installation?.state === 'corrupt') return 'corrupt';
  if (app?.selectionMissing) return 'missing';
  if (app?.linked) return app.source === 'managed' ? 'managed' : 'linked';
  if (app?.detected) return 'detected';
  if (distribution?.offer) return 'installable';
  return 'unavailable';
}
/** Etiquetas de estado que no prometen capacidades ausentes. */
export const STATE_LABELS: Record<AppState, string> = {
  checking: 'Comprobando…',
  managed: 'Instalada por NB Hub',
  linked: 'Vinculada a NB Hub',
  detected: 'Detectada sin vincular',
  missing: 'La copia elegida no está disponible',
  installable: 'Disponible para instalar',
  unavailable: 'Sin instalación compatible',
  upcoming: 'Próximamente',
  corrupt: 'Requiere reparación'
};
/** Identificadores de filtro del tablero de aplicaciones. */
export type CatalogFilter = 'all' | 'installed' | 'detected' | 'installable' | 'upcoming';
/** Etiquetas base de los filtros del catálogo. */
export const CATALOG_FILTERS: readonly { id: CatalogFilter; label: string }[] = [
  { id: 'all', label: 'Todas' },
  { id: 'installed', label: 'En este equipo' },
  { id: 'detected', label: 'Detectadas' },
  { id: 'installable', label: 'Instalables' },
  { id: 'upcoming', label: 'Próximas' }
];
/** Calcula previamente los filtros que tienen al menos una aplicación para no mostrar pestañas vacías. */
export function availableFilters(
  overview: Overview | null,
  distributions: Partial<Record<AppId, DistributionView | null>>
): readonly { id: CatalogFilter; label: string }[] {
  const counts = summary(overview, distributions);
  return CATALOG_FILTERS.filter((item) => {
    if (item.id === 'all') return true;
    if (item.id === 'installed') return counts.installed > 0;
    if (item.id === 'detected') return counts.detected > 0;
    if (item.id === 'installable') return counts.installable > 0;
    return counts.upcoming > 0;
  });
}
/** Agrega únicamente métricas calculables del inventario y las ofertas confirmadas. */
export function summary(
  overview: Overview | null,
  distributions: Partial<Record<AppId, DistributionView | null>>
) {
  const apps = overview?.apps.filter((app) => APPS.some((item) => item.id === app.id)) ?? [];
  return {
    installed: apps.filter((app) => app.installed).length,
    detected: apps.filter((app) => app.detected && !app.linked && !app.selectionMissing).length,
    managed: apps.filter((app) => app.source === 'managed' && app.linked).length,
    installable: APPS.filter(
      (app) =>
        isManagedApp(app.id) &&
        appState(app.id, overview, distributions[app.id] ?? null) === 'installable'
    ).length,
    upcoming: APPS.filter((app) => !isManagedApp(app.id)).length
  };
}
