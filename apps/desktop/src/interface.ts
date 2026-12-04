/** Densidades admitidas por el catálogo de aplicaciones. */
export type AppLayout = 'small' | 'medium' | 'large' | 'list';
/** Secciones de primer nivel de la carcasa del Hub. */
export type View = 'apps' | 'connections' | 'resources' | 'settings' | 'profile';
/** Familias locales admitidas sin descargar fuentes del exterior. */
export const FONTS = [
  'Inter',
  'Fira Sans',
  'IBM Plex Sans',
  'Atkinson Hyperlegible',
  'Source Sans 3'
] as const;
/** Familia empaquetada elegida para toda la interfaz. */
export type Font = (typeof FONTS)[number];
/** Preferencias de carcasa; no contiene permisos ni secretos. */
export interface InterfacePreferences {
  layout: AppLayout;
  sidebarCollapsed: boolean;
  scale: number;
  font: Font;
  locale: 'es' | 'en' | 'pt';
  lastView: View;
  startView: View | 'last';
  installedOnly: boolean;
}
/** Escalas nativas revisadas para mantener geometría y menús dentro del viewport. */
export const SCALES = [75, 90, 100, 110, 125, 150] as const;
/** Opciones persistentes de densidad con iconos del catálogo común. */
export const LAYOUTS = [
  { value: 'small', label: 'Cuadrícula pequeña', icon: 'grid-small' },
  { value: 'medium', label: 'Cuadrícula mediana', icon: 'grid' },
  { value: 'large', label: 'Cuadrícula grande', icon: 'grid-large' },
  { value: 'list', label: 'Lista', icon: 'list' }
] as const;
/** IBM Plex Sans es la fuente predeterminada de la suite; fallback seguro cuando no existen preferencias locales válidas. */
export const DEFAULT_INTERFACE: InterfacePreferences = {
  layout: 'medium',
  sidebarCollapsed: false,
  scale: 100,
  font: 'IBM Plex Sans',
  locale: 'es',
  lastView: 'apps',
  startView: 'last',
  installedOnly: false
};
const KEY = 'nb.hub.interface.v1';
/** Valida cada preferencia por separado para recuperar archivos antiguos o corruptos. */
export function parseInterface(raw: string | null): InterfacePreferences {
  let value: Partial<Omit<InterfacePreferences, 'font'>> & { font?: unknown } = {};
  try {
    value = JSON.parse(raw ?? '{}') ?? {};
  } catch {
    /* Recuperar preferencias individuales válidas. */
  }
  return {
    layout: LAYOUTS.some((item) => item.value === value.layout) ? value.layout! : 'medium',
    sidebarCollapsed: value.sidebarCollapsed === true,
    scale:
      value.scale === 80
        ? 75
        : SCALES.includes(value.scale as (typeof SCALES)[number])
          ? value.scale!
          : 100,
    font:
      FONTS.find((font) => font === value.font) ??
      (value.font === 'inter' || value.font === 'system' ? 'Inter' : DEFAULT_INTERFACE.font),
    locale: ['es', 'en', 'pt'].includes(value.locale ?? '') ? value.locale! : 'es',
    lastView: ['apps', 'connections', 'resources', 'settings', 'profile'].includes(
      value.lastView ?? ''
    )
      ? value.lastView!
      : 'apps',
    startView: ['last', 'apps', 'connections', 'resources', 'settings'].includes(
      value.startView ?? ''
    )
      ? value.startView!
      : 'last',
    installedOnly: value.installedOnly === true
  };
}
/** Lee preferencias sin convertir un fallo de almacenamiento en un fallo del arranque. */
export function readInterface(): InterfacePreferences {
  try {
    return parseInterface(localStorage.getItem(KEY));
  } catch {
    return { ...DEFAULT_INTERFACE };
  }
}
/** Persiste preferencias e informa de fallo para mostrar un aviso honesto. */
export function saveInterface(value: InterfacePreferences): boolean {
  try {
    localStorage.setItem(KEY, JSON.stringify(value));
    return true;
  } catch {
    return false;
  }
}
/** Selecciona una familia local sin alterar la escala nativa. */
export function applyFont(font: Font) {
  document.documentElement.dataset.font = font;
}
