import assert from 'node:assert/strict';
import test from 'node:test';
import { pickNewest } from './resource.ts';
const state = (days: number, sequence: number, epoch = 'a') => ({
  cadaDias: days,
  revision: { epoch, sequence }
});
test('una consulta antigua no revierte un cambio confirmado', () => {
  assert.deepEqual(pickNewest(state(7, 2), state(1, 1)), state(7, 2));
});
test('la reconexion admite una autoridad nueva aunque su secuencia sea menor', () => {
  assert.deepEqual(pickNewest(state(7, 9), state(1, 0, 'b')), state(1, 0, 'b'));
});
test('una confirmacion nueva sustituye el valor anterior', () => {
  assert.deepEqual(pickNewest(state(1, 1), state(7, 2)), state(7, 2));
});
