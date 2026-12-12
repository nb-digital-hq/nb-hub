import { describe, it, expect } from 'vitest';
import { APPS, summary } from './catalog';
import { FONTS, SCALES, parseInterface } from './interface';

describe('inventario y preferencias de la suite', () => {
  it('muestra exactamente seis aplicaciones oficiales, sin el propio hub', () => {
    expect(APPS.map((app) => app.id)).toEqual([
      'nb.sound',
      'nb.books',
      'nb.selfcare',
      'nb.capital',
      'nb.vault',
      'nb.memory'
    ]);
    expect(summary(null, {})).toEqual({
      installed: 0,
      detected: 0,
      managed: 0,
      installable: 0,
      upcoming: 3
    });
  });
  it('conserva las cinco familias y seis escalas exactas', () => {
    expect(FONTS).toEqual([
      'Inter',
      'Fira Sans',
      'IBM Plex Sans',
      'Atkinson Hyperlegible',
      'Source Sans 3'
    ]);
    expect(SCALES).toEqual([75, 90, 100, 110, 125, 150]);
    for (const font of FONTS)
      for (const scale of SCALES)
        expect(parseInterface(JSON.stringify({ font, scale }))).toMatchObject({ font, scale });
  });
  it('migra preferencias previas sin perder densidad ni navegación', () => {
    for (const [old, font] of [
      ['plex', 'IBM Plex Sans'],
      ['inter', 'Inter'],
      ['system', 'Inter']
    ])
      expect(
        parseInterface(
          JSON.stringify({ font: old, scale: 80, layout: 'list', lastView: 'resources' })
        )
      ).toMatchObject({
        font,
        scale: 75,
        layout: 'list',
        lastView: 'resources',
        startView: 'last'
      });
    expect(parseInterface('{"startView":"connections"}').startView).toBe('connections');
  });
});
