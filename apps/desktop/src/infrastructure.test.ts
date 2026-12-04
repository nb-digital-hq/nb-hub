import test from 'node:test';
import assert from 'node:assert/strict';
import { modelPercent, tokenFormat, infrastructureError } from './infrastructure-status.ts';
test('progreso acotado y formato local sin prometer autenticación remota', () => {
  assert.equal(modelPercent(50, 200), 25);
  assert.equal(modelPercent(300, 200), 100);
  assert.equal(modelPercent(1, 0), 0);
  assert.equal(tokenFormat('0123456789012345'), true);
  assert.equal(tokenFormat('0000000000000000'), false);
  assert.equal(tokenFormat('1234 5678 9012 3456'), false);
  assert.match(infrastructureError('PORT_REMOTE_NOT_CONFIGURED'), /no están conectados/);
});
test('mensajes de integridad y custodia no reflejan entradas privadas', () => {
  assert.match(infrastructureError('BACKUP_AUTHENTICATION_FAILED'), /autenticar/);
  assert.equal(infrastructureError('secret user input'), infrastructureError({}));
  assert.match(infrastructureError('MODEL_IDENTITY_CHANGED'), /rechazó/);
});
