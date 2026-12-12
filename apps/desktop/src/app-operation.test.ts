import assert from 'node:assert/strict';
import test from 'node:test';
import { mergeDistribution, ownJob, downloadProgress } from './app-operation.ts';
import type { DistributionView } from './ipc.ts';
const idle: DistributionView = {
  offer: null,
  prepared: null,
  installation: null,
  package: null,
  job: null,
  busy: false,
  updateAvailable: false,
  metadata: null,
  metadataSupported: true
};
test('la exclusión conserva la instantánea de cada app y el progreso nunca se atribuye a otra', () => {
  const previous = {
    ...idle,
    offer: { artifactId: 'books-1', version: '1.0', bytes: 100 },
    package: { state: 'partial' as const, bytes: 25 }
  };
  const active = {
    ...idle,
    busy: true,
    job: {
      targetApp: 'nb.books' as const,
      kind: 'prepare' as const,
      progress: { bytes: 50, total: 100 }
    }
  };
  const merged = mergeDistribution(previous, active);
  assert.equal(merged.offer, previous.offer);
  assert.equal(merged.package, previous.package);
  assert.equal(ownJob('nb.sound', merged, null), null);
  assert.equal(ownJob('nb.books', merged, null)?.progress?.bytes, 50);
  assert.equal(mergeDistribution(merged, idle).offer, null);
  assert.equal(ownJob('nb.selfcare', idle, 'catalog')?.kind, 'catalog');
});
test('una actualización de B no modifica el estado conservado de A', () => {
  const books = { ...idle, prepared: { artifactId: 'books-1', version: '1', bytes: 100 } };
  const sound = { ...idle, offer: { artifactId: 'sound-1', version: '2', bytes: 50 } };
  const next = mergeDistribution(sound, { ...idle, busy: true });
  assert.equal(next.prepared, null);
  assert.equal(books.prepared.artifactId, 'books-1');
});
test('el progreso distingue un total desconocido, limita el porcentaje y conserva los bytes para diagnóstico', () => {
  assert.deepEqual(downloadProgress(45, 100), { bytes: 45, total: 100, percent: 45 });
  assert.equal(downloadProgress(120, 100).percent, 100);
  assert.equal(downloadProgress(0, 0).percent, null);
  assert.deepEqual(downloadProgress(-4, NaN), { bytes: 0, total: 0, percent: null });
});
