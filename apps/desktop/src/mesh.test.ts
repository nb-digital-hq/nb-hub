import assert from 'node:assert/strict';
import test from 'node:test';
import { meshError, presenceScope } from './mesh-status.ts';
test('Mesh solo anuncia presencia propia; los errores desconocidos no reflejan rutas ni secretos', () => {
  assert.deepEqual(presenceScope, { app: 'nb.hub', capability: 'mesh.presence' });
  const secret = 'PRIVATE KEY /home/persona/secreto';
  assert.equal(
    meshError(secret),
    'No se pudo completar la operación de Mesh. Vuelve a intentarlo.'
  );
  assert.ok(!meshError(secret).includes(secret));
});
test('cambio de clave, expiración y revocación son fallos distintos', () => {
  assert.match(meshError('MESH_IDENTITY_CHANGED'), /identidad/);
  assert.match(meshError('MESH_INVITATION_EXPIRED'), /caducado/);
  assert.match(meshError('MESH_REVOKED'), /revocado/);
});
