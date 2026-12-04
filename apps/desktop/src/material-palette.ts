import {
  argbFromHex,
  hexFromArgb,
  Hct,
  MaterialDynamicColors,
  SchemeTonalSpot
} from '@ktibow/material-color-utilities-nightly';

/** Derivación secundaria Material 3. themePalette impone después los colores canónicos. */
export function materialPalette(
  seed: string,
  dark: boolean,
  highContrast = false
): Record<string, string> {
  if (!/^#[0-9a-f]{6}$/i.test(seed)) throw new Error('INVALID_COLOR_SEED');
  const scheme = new SchemeTonalSpot(Hct.fromInt(argbFromHex(seed)), dark, highContrast ? 1 : 0);
  return Object.fromEntries(
    new MaterialDynamicColors().allColors.map((role) => [
      `--m3c-${role.name.replaceAll('_', '-')}`,
      hexFromArgb(role.getArgb(scheme))
    ])
  );
}
