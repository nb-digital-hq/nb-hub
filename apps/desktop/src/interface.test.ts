import assert from 'node:assert/strict';
import test from 'node:test';
import { DEFAULT_INTERFACE, parseInterface } from './interface.ts';
test('preferencias inválidas recuperan valores seguros sin aceptar escala arbitraria', () => {
  for (const value of [
    '{',
    'null',
    '[]',
    '42',
    '{"scale":10000,"layout":"unknown","font":"remote"}'
  ])
    assert.deepEqual(parseInterface(value), DEFAULT_INTERFACE);
});
test('la disposición, el riel, la escala y la navegación sobreviven a la serialización', () => {
  const value = {
    ...DEFAULT_INTERFACE,
    layout: 'list' as const,
    sidebarCollapsed: true,
    scale: 125,
    font: 'IBM Plex Sans' as const,
    lastView: 'settings' as const,
    installedOnly: true
  };
  assert.deepEqual(parseInterface(JSON.stringify(value)), value);
  assert.equal(parseInterface('{"layout":"large","scale":0}').layout, 'large');
  assert.equal(parseInterface('{"layout":"large","scale":0}').scale, 100);
});
