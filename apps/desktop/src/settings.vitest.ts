import { describe, it, expect } from 'vitest';
import { render } from 'svelte/server';
import { readFileSync, readdirSync } from 'node:fs';
import SettingsView from './SettingsView.svelte';
import { strings, translate, type Locale } from './i18n';
import { messages, localize } from './messages';
import { DEFAULT_INTERFACE } from './interface';
import { parseAppearance, THEMES } from './appearance';

describe('ajustes e idiomas completos', () => {
  it('cada clave contiene tres traducciones y cada mensaje operativo dos', () => {
    for (const values of Object.values(strings)) {
      expect(values).toHaveLength(3);
      expect(values.every((value) => value.trim().length)).toBe(true);
    }
    for (const values of Object.values(messages)) {
      expect(values).toHaveLength(2);
      expect(values.every((value) => value.trim().length)).toBe(true);
    }
    for (const theme of THEMES) expect(messages[theme.nombre], theme.nombre).toBeDefined();
  });
  it('no permite mensajes literales sin traducción en llamadas visibles', () => {
    const missing = new Set<string>();
    for (const file of readdirSync('src').filter(
      (name) => /\.(svelte|ts)$/.test(name) && !name.includes('test')
    )) {
      const text = readFileSync(`src/${file}`, 'utf8');
      for (const match of text.matchAll(/\b(?:l|notify|onnotice)\(\s*'([^']+)'/g))
        if (!messages[match[1]]) missing.add(match[1]);
    }
    expect([...missing]).toEqual([]);
  });
  for (const locale of ['es', 'en', 'pt'] as Locale[])
    it(`estructura de seis categorías en ${locale}`, () => {
      const html = render(SettingsView, {
        props: {
          appearance: parseAppearance(null),
          ui: { ...DEFAULT_INTERFACE, locale },
          persistenceWarning: false,
          onappearance: () => {},
          oninterface: () => {},
          onnotice: () => {}
        }
      }).body;
      for (const key of ['general', 'appearance', 'privacy', 'controls', 'about'] as const)
        expect(html).toContain(translate(locale, key));
      expect((html.match(/aria-current="page"/g) ?? []).length).toBe(1);
      expect(html).toContain(translate(locale, 'startView'));
    });
  for (const locale of ['es', 'en', 'pt'] as Locale[])
    it(`apariencia completa en ${locale}`, () => {
      const html = render(SettingsView, {
        props: {
          section: 'appearance',
          appearance: parseAppearance(null),
          ui: { ...DEFAULT_INTERFACE, locale },
          persistenceWarning: false,
          onappearance: () => {},
          oninterface: () => {},
          onnotice: () => {}
        }
      }).body;
      for (const family of [
        'Inter',
        'Fira Sans',
        'IBM Plex Sans',
        'Atkinson Hyperlegible',
        'Source Sans 3'
      ])
        expect(html).toContain(`data-font="${family}"`);
      expect((html.match(/data-scale=/g) ?? []).length).toBe(6);
      expect((html.match(/data-design-style=/g) ?? []).length).toBe(3);
      expect((html.match(/data-theme-id=/g) ?? []).length).toBe(100);
      expect(html).toContain(translate(locale, 'sample'));
      expect(html).toContain('role="radiogroup"');
    });
  it('traduce el resumen del catálogo sin incluir el hub', () => {
    expect(localize('en', 'De las 6 aplicaciones de la suite.')).toBe(
      'Of the 6 suite applications.'
    );
  });
});
