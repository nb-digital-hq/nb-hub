import assert from 'node:assert/strict';
import test from 'node:test';
import { readFileSync } from 'node:fs';
import { createHash } from 'node:crypto';
import {
  THEMES,
  GROUPS,
  DARK_THEME,
  LIGHT_THEME,
  DESIGN_STYLES,
  DEFAULT_DESIGN_STYLE,
  parseAppearance,
  selectedTheme,
  themePalette,
  contrast
} from './appearance.ts';
import { DESIGN_STYLE_CATALOG } from './lenguajes/contrato.ts';

test('catálogo de 100 IDs únicos con 70 temas de apps y 30 personales', () => {
  assert.equal(THEMES.length, 100);
  assert.equal(new Set(THEMES.map((theme) => theme.id)).size, 100);
  assert.equal(THEMES.filter((theme) => theme.grupo === 'personal').length, 30);
  for (const group of new Set(
    THEMES.filter((theme) => theme.grupo !== 'personal').map((theme) => theme.grupo)
  ))
    assert.equal(THEMES.filter((theme) => theme.grupo === group).length, 10);
});
test('los colores canónicos prevalecen en modo normal y contraste alto, incluidos OLED y papel', () => {
  for (const theme of THEMES)
    for (const high of [false, true]) {
      const p = themePalette(theme, high),
        c = theme.colores;
      for (const [role, key] of Object.entries({
        surface: 'fondo',
        'surface-container-low': 'fondoElevado',
        'surface-container': 'superficie',
        'surface-container-high': 'superficieAlt',
        outline: 'borde',
        'on-surface': 'texto',
        'on-surface-variant': 'textoSec',
        'on-surface-muted': 'textoMuted',
        primary: 'acento',
        'primary-strong': 'acentoFuerte',
        success: 'exito',
        error: 'peligro',
        warning: 'advertencia'
      }))
        assert.equal(p[`--m3c-${role}`], c[key as keyof typeof c], `${theme.id}: ${role}`);
      for (const bg of ['fondo', 'fondoElevado'] as const) {
        assert.ok(contrast(c.texto, c[bg]) >= 7, theme.id);
        assert.ok(contrast(c.textoSec, c[bg]) >= 4.5, theme.id);
        assert.ok(contrast(c.acento, c[bg]) >= 4.5, theme.id);
      }
      for (const role of [
        'primary',
        'success',
        'error',
        'warning',
        'primary-container',
        'secondary-container',
        'tertiary-container',
        'error-container'
      ])
        assert.ok(
          contrast(p[`--m3c-on-${role}`], p[`--m3c-${role}`]) >= 4.5,
          `${theme.id}: ${role}`
        );
    }
});
test('migración conserva modo y contraste, reemplaza acentos libres por el par oficial', () => {
  for (const mode of ['dark', 'light', 'system']) {
    const a = parseAppearance(
      null,
      JSON.stringify({ theme: mode, seed: '#8266c7', highContrast: true })
    );
    assert.equal(a.themeId, mode === 'light' ? LIGHT_THEME : DARK_THEME);
    assert.equal(a.followSystem, mode === 'system');
    assert.equal(a.highContrast, true);
  }
});
test('preferencias válidas sobreviven; entradas dañadas recuperan la fábrica sin aceptar IDs inexistentes', () => {
  const value = {
    themeId: THEMES[80].id,
    designStyle: 'cupertino' as const,
    followSystem: false,
    highContrast: true,
    reducedMotion: true
  };
  assert.deepEqual(parseAppearance(JSON.stringify(value)), value);
  assert.equal(
    parseAppearance(JSON.stringify({ themeId: THEMES[10].id, designStyle: 'fluent' })).designStyle,
    'fluent'
  );
  assert.equal(
    parseAppearance(JSON.stringify({ themeId: THEMES[10].id, designStyle: 'unknown' })).designStyle,
    DEFAULT_DESIGN_STYLE
  );
  assert.equal(
    parseAppearance(JSON.stringify({ themeId: THEMES[10].id })).designStyle,
    DEFAULT_DESIGN_STYLE
  );
  assert.deepEqual(DESIGN_STYLES, ['material', 'cupertino', 'fluent']);
  for (const raw of ['{', 'null', '[]', '42', '{"themeId":"missing"}'])
    assert.deepEqual(parseAppearance(raw), parseAppearance(null));
  assert.equal(selectedTheme({ ...value, followSystem: true }, true).id, DARK_THEME);
  assert.equal(selectedTheme({ ...value, followSystem: true }, false).id, LIGHT_THEME);
});
test('el catálogo incorporado coincide con los bytes canónicos revisados', () => {
  const source = readFileSync(new URL('./temas_suite.json', import.meta.url));
  assert.equal(
    createHash('sha256').update(source).digest('hex'),
    '997dab56378a68db58fb9f737f0649cb32ed638a36bb0ecc80b5c28b20c0df81'
  );
});

test('orden canónico: Hub, otras seis apps y personal al final', () => {
  assert.deepEqual(
    GROUPS.map(([id]) => id),
    [
      'nb_hub',
      'nb_books',
      'nb_selfcare',
      'nb_sound',
      'nb_capital',
      'nb_vault',
      'nb_memory',
      'personal'
    ]
  );
});

test('los lenguajes de diseño no mencionan marcas ni sistemas operativos ajenos en la interfaz', () => {
  const forbidden = /\b(apple|microsoft|google|windows|macos|ios|android|tahoe|winui)\b/i;
  const i18nSource = readFileSync(new URL('./i18n.ts', import.meta.url), 'utf8');
  assert.equal(forbidden.test(i18nSource), false);
  for (const style of DESIGN_STYLE_CATALOG) {
    for (const value of [...Object.values(style.labels), ...Object.values(style.descriptions)]) {
      assert.equal(forbidden.test(value), false, `${style.id}: ${value}`);
    }
  }
});

test('toda referencia visible a una aplicación de la suite incluye el prefijo NB', () => {
  const unprefixed = /(?<!NB )\b(Sound|Books|SelfCare|Capital|Vault|Memory|Hub)\b/;
  for (const file of ['./i18n.ts', './messages.ts']) {
    const source = readFileSync(new URL(file, import.meta.url), 'utf8');
    for (const line of source.split('\n')) {
      if (line.trimStart().startsWith('//') || line.trimStart().startsWith('*')) continue;
      if (line.includes('Emerald Vault')) continue;
      assert.equal(unprefixed.test(line), false, `${file}: ${line}`);
    }
  }
});
test('la foto de perfil llena el círculo: los avatares no conservan el relleno del botón', () => {
  const css = readFileSync(new URL('./style.css', import.meta.url), 'utf8');
  for (const selector of ['.profile-avatar', '.profile-avatar-lg']) {
    const bloque =
      css.match(new RegExp(`\\n${selector.replace('.', '\\.')} \\{([^}]*)\\}`))?.[1] ?? '';
    assert.match(bloque, /\n\s*padding: 0;/, `${selector} sin padding: 0`);
  }
});
