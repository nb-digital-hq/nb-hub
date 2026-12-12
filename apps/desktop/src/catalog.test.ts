import assert from 'node:assert/strict';
import test from 'node:test';
import { APPS, appState, availableFilters, summary } from './catalog.ts';
import type { AppId, Overview, DistributionView } from './ipc.ts';
const empty: Overview = {
  apps: [],
  hostReady: false,
  soundConnected: false,
  soundAuthorized: false,
  soundRevoked: false,
  booksConnected: false,
  booksAuthorized: false,
  booksRevoked: false,
  selfcareConnected: false,
  selfcareAuthorized: false,
  selfcareRevoked: false,
  platform: 'linux',
  discovery: { ready: true, watching: true, limited: false, revision: 1 }
};
const offer = { offer: { artifactId: 'fixture', version: '1.0.0', bytes: 1 } } as DistributionView;
test('seis aplicaciones sin incluir el hub y tres futuras, sin convertirlas en instalables', () => {
  assert.equal(APPS.length, 6);
  assert.equal(new Set(APPS.map((app) => app.id)).size, 6);
  for (const id of ['nb.capital', 'nb.vault', 'nb.memory'] as const)
    assert.equal(appState(id, empty, offer), 'upcoming');
  assert.equal(
    APPS.some((app) => String(app.id) === 'nb.hub'),
    false
  );
  assert.equal(appState('nb.sound', empty, offer), 'installable');
  assert.deepEqual(
    availableFilters(empty, {}).map((f) => f.id),
    ['all', 'upcoming']
  );
  assert.deepEqual(
    availableFilters(empty, { 'nb.sound': offer }).map((f) => f.id),
    ['all', 'installable', 'upcoming']
  );
});
test('distingue detectada, selección perdida y copia administrada sin ocultar una corrupción', () => {
  const base = {
    id: 'nb.sound' as const,
    installed: true,
    linked: false,
    detected: true,
    source: 'standard' as const,
    candidateCount: 1,
    selectionMissing: false,
    version: null
  };
  assert.equal(appState('nb.sound', { ...empty, apps: [base] }, null), 'detected');
  assert.equal(
    appState('nb.sound', { ...empty, apps: [{ ...base, selectionMissing: true }] }, offer),
    'missing'
  );
  const managed = { ...empty, apps: [{ ...base, linked: true, source: 'managed' as const }] };
  assert.equal(appState('nb.sound', managed, offer), 'managed');
  assert.equal(
    appState('nb.sound', managed, {
      ...offer,
      installation: { state: 'corrupt', artifactId: 'fixture', version: '1.0.0' }
    }),
    'corrupt'
  );
  assert.deepEqual(
    summary(
      {
        ...managed,
        apps: [
          ...managed.apps,
          {
            id: 'nb.hub' as unknown as AppId,
            installed: true,
            linked: false,
            detected: true,
            source: 'standard',
            candidateCount: 1,
            selectionMissing: false,
            version: '0.1.0'
          }
        ]
      },
      {}
    ),
    {
      installed: 1,
      detected: 0,
      managed: 1,
      installable: 0,
      upcoming: 3
    }
  );
});
