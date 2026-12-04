import catalog from './temas_suite.json' with { type: 'json' };
import { materialPalette } from './material-palette.ts';
import { DEFAULT_DESIGN_STYLE, parseDesignStyle, type DesignStyle } from './lenguajes/contrato.ts';
export { DESIGN_STYLES, DEFAULT_DESIGN_STYLE, type DesignStyle } from './lenguajes/contrato.ts';

/** Catálogo canónico de 100 temas; sus colores prevalecen sobre roles derivados. */
export const THEMES = catalog.temas;
/** Tema declarado por la suite, sin paletas independientes inventadas por la vista. */
export type SuiteTheme = (typeof THEMES)[number];
/** Predeterminado oscuro propio de NB Hub. */
export const DARK_THEME = 'hub_forja_nocturna';
/** Predeterminado claro propio de NB Hub. */
export const LIGHT_THEME = 'hub_terracota_solar';
/** Preferencias de tema, lenguaje de diseño y accesibilidad que se persisten en este escritorio. */
export interface Appearance {
  themeId: string;
  designStyle: DesignStyle;
  followSystem: boolean;
  highContrast: boolean;
  reducedMotion: boolean;
}
/** Orden de grupos: Hub, otras apps y estilos personales al final. */
export const GROUPS = [
  ['nb_hub', 'NB Hub'],
  ['nb_books', 'NB Books'],
  ['nb_selfcare', 'NB SelfCare'],
  ['nb_sound', 'NB Sound'],
  ['nb_capital', 'NB Capital'],
  ['nb_vault', 'NB Vault'],
  ['nb_memory', 'NB Memory'],
  ['personal', 'personal']
] as const;
const KEY = 'nb.hub.appearance.v2';
/** Recupera preferencias válidas y migra el formato anterior sin bloquear el arranque. */
export function parseAppearance(raw: string | null, legacy: string | null = null): Appearance {
  const fallback: Appearance = {
    themeId: DARK_THEME,
    designStyle: DEFAULT_DESIGN_STYLE,
    followSystem: false,
    highContrast: false,
    reducedMotion: false
  };
  try {
    const value = JSON.parse(raw ?? 'null');
    if (value && THEMES.some((t) => t.id === value.themeId))
      return {
        themeId: value.themeId,
        designStyle: parseDesignStyle(value.designStyle),
        followSystem: value.followSystem === true,
        highContrast: value.highContrast === true,
        reducedMotion: value.reducedMotion === true
      };
    // Los antiguos acentos libres se sustituyen por el par oficial. Se conserva el modo.
    const old = JSON.parse(legacy ?? 'null');
    if (old && ['system', 'dark', 'light'].includes(old.theme))
      return {
        ...fallback,
        themeId: old.theme === 'light' ? LIGHT_THEME : DARK_THEME,
        followSystem: old.theme === 'system',
        highContrast: old.highContrast === true
      };
  } catch {
    /* Preferencias dañadas: recuperar el tema oficial oscuro. */
  }
  return fallback;
}
/** Lee preferencias locales con fallback explícito si el almacenamiento no responde. */
export function readAppearance(): Appearance {
  try {
    const old = localStorage.getItem('nb.hub.appearance.v1');
    const original = localStorage.getItem('nb.hub.theme');
    return parseAppearance(
      localStorage.getItem(KEY),
      old ?? (original ? JSON.stringify({ theme: original }) : null)
    );
  } catch {
    return parseAppearance(null);
  }
}
/** Resuelve la preferencia frente al modo del sistema sin cambiar el tema guardado. */
export function selectedTheme(appearance: Appearance, systemDark = false): SuiteTheme {
  const id = appearance.followSystem ? (systemDark ? DARK_THEME : LIGHT_THEME) : appearance.themeId;
  return THEMES.find((theme) => theme.id === id) ?? THEMES[0];
}
/** Calcula contraste relativo para elegir texto legible sobre roles de la paleta. */
export function contrast(first: string, second: string): number {
  const luminance = (hex: string) => {
    const c = [1, 3, 5]
      .map((i) => parseInt(hex.slice(i, i + 2), 16) / 255)
      .map((v) => (v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4));
    return c[0] * 0.2126 + c[1] * 0.7152 + c[2] * 0.0722;
  };
  const a = luminance(first),
    b = luminance(second);
  return (Math.max(a, b) + 0.05) / (Math.min(a, b) + 0.05);
}
const ink = (background: string) =>
  contrast('#000000', background) >= contrast('#ffffff', background) ? '#000000' : '#ffffff';
/** El catálogo es autoridad. MCU solo aporta los roles secundarios no declarados. */
export function themePalette(theme: SuiteTheme, highContrast = false): Record<string, string> {
  const c = theme.colores;
  return {
    ...materialPalette(theme.semillaMarca, theme.modo === 'oscuro', highContrast),
    '--m3c-background': c.fondo,
    '--m3c-surface': c.fondo,
    '--m3c-surface-dim': c.fondo,
    '--m3c-surface-bright': c.fondoElevado,
    '--m3c-surface-container-lowest': c.fondo,
    '--m3c-surface-container-low': c.fondoElevado,
    '--m3c-surface-container': c.superficie,
    '--m3c-surface-container-high': c.superficieAlt,
    '--m3c-surface-container-highest': c.superficieAlt,
    '--m3c-outline': c.borde,
    '--m3c-outline-variant': c.borde,
    '--m3c-on-background': c.texto,
    '--m3c-on-surface': c.texto,
    '--m3c-on-surface-variant': c.textoSec,
    '--m3c-on-surface-muted': c.textoMuted,
    '--m3c-primary': c.acento,
    '--m3c-primary-strong': c.acentoFuerte,
    '--m3c-on-primary': ink(c.acento),
    '--m3c-success': c.exito,
    '--m3c-on-success': ink(c.exito),
    '--m3c-error': c.peligro,
    '--m3c-on-error': ink(c.peligro),
    '--m3c-warning': c.advertencia,
    '--m3c-on-warning': ink(c.advertencia)
  };
}
let appliedId = '';
/** Aplica roles y accesibilidad; informa si no pudo persistir la preferencia. */
export function applyAppearance(appearance: Appearance, persist = true): boolean {
  const theme = selectedTheme(appearance, matchMedia('(prefers-color-scheme: dark)').matches);
  const identity = `${theme.id}:${appearance.highContrast}`;
  const root = document.documentElement;
  if (identity !== appliedId) {
    for (const [role, color] of Object.entries(themePalette(theme, appearance.highContrast)))
      root.style.setProperty(role, color);
    appliedId = identity;
  }
  root.dataset.theme = theme.modo === 'oscuro' ? 'dark' : 'light';
  root.dataset.themeId = theme.id;
  root.dataset.style = parseDesignStyle(appearance.designStyle);
  root.dataset.paper = String(theme.papel);
  root.dataset.contrast = appearance.highContrast ? 'high' : 'normal';
  root.dataset.movimiento = appearance.reducedMotion ? 'reducido' : 'normal';
  if (persist) {
    try {
      localStorage.setItem(KEY, JSON.stringify(appearance));
    } catch {
      return false;
    }
  }
  return true;
}
