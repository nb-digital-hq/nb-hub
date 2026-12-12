import assert from 'node:assert/strict';
import { mkdtemp, readFile, rm, writeFile, symlink, copyFile } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { resolve } from 'node:path';
import { spawnSync } from 'node:child_process';
import test from 'node:test';
import { exportBundle, checkBundle } from './shared-export.mjs';
import { digest, inventoryId, manifestName, verifyBundle } from './verify-shared.mjs';

async function fixture(run) {
  const directory = await mkdtemp(resolve(tmpdir(), 'nb-shared-test-'));
  try { await run(directory); } finally { await rm(directory, { recursive: true, force: true }); }
}

test('dos exportaciones de la misma fuente producen los mismos bytes e identidad', async () => {
  await fixture(async (root) => {
    const first = await exportBundle(resolve(root, 'first'));
    const second = await exportBundle(resolve(root, 'second'));
    assert.equal(first.bundle_id, second.bundle_id);
    for (const file of [...Object.keys(first.files), manifestName]) {
      assert.deepEqual(await readFile(resolve(root, 'first', file)), await readFile(resolve(root, 'second', file)));
    }
    await checkBundle(resolve(root, 'first'));
  });
});

test('el verificador incluido funciona sin importar modulos del checkout canonico', async () => {
  await fixture(async (root) => {
    const bundle = resolve(root, 'bundle');
    await exportBundle(bundle);
    const result = spawnSync(process.execPath, [resolve(bundle, 'verify.mjs')], { cwd: root, encoding: 'utf8', shell: false });
    assert.equal(result.status, 0, result.stderr);
  });
});

test('no se sobrescribe un directorio existente', async () => {
  await fixture(async (root) => {
    const bundle = resolve(root, 'bundle');
    await exportBundle(bundle);
    const before = await readFile(resolve(bundle, manifestName));
    await assert.rejects(exportBundle(bundle), { code: 'EEXIST' });
    assert.deepEqual(await readFile(resolve(bundle, manifestName)), before);
  });
});

test('modificar, agregar o quitar fuente invalida la integridad del bundle', async () => {
  await fixture(async (root) => {
    const bundle = resolve(root, 'bundle');
    await exportBundle(bundle);
    await writeFile(resolve(bundle, 'LICENSE'), 'alterado');
    await assert.rejects(verifyBundle(bundle), /BUNDLE_HASH_MISMATCH/);
    const extra = resolve(root, 'extra');
    await exportBundle(extra);
    await writeFile(resolve(extra, 'extra.rs'), '');
    await assert.rejects(verifyBundle(extra), /BUNDLE_INVENTORY_MISMATCH/);
    const missing = resolve(root, 'missing');
    await exportBundle(missing);
    await rm(resolve(missing, 'LICENSE'));
    await assert.rejects(verifyBundle(missing), /BUNDLE_INVENTORY_MISMATCH/);
  });
});

test('una copia resellada sigue detectandose como distinta de la fuente canonica', async () => {
  await fixture(async (root) => {
    const bundle = resolve(root, 'bundle');
    const manifest = await exportBundle(bundle);
    const bytes = Buffer.from('fuente diferente');
    await writeFile(resolve(bundle, 'LICENSE'), bytes);
    manifest.files.LICENSE = digest(bytes);
    manifest.bundle_id = inventoryId(manifest.files);
    await writeFile(resolve(bundle, manifestName), JSON.stringify(manifest));
    await verifyBundle(bundle);
    await assert.rejects(checkBundle(bundle), /BUNDLE_DIFFERS_FROM_CANONICAL_SOURCE/);
  });
});

test('los symlinks de fuente se rechazan', { skip: process.platform === 'win32' }, async () => {
  await fixture(async (root) => {
    const bundle = resolve(root, 'bundle');
    await exportBundle(bundle);
    await copyFile(resolve(bundle, 'LICENSE'), resolve(root, 'outside'));
    await rm(resolve(bundle, 'LICENSE'));
    await symlink(resolve(root, 'outside'), resolve(bundle, 'LICENSE'));
    await assert.rejects(verifyBundle(bundle), /BUNDLE_SYMLINK_REJECTED/);
  });
});
