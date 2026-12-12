import test from 'node:test';
import assert from 'node:assert/strict';
import { mkdtemp, writeFile, symlink, rm } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { manifest } from './release-manifest.mjs';
import { inventory, digest, findOne } from './release-layout.mjs';
import { licenseFiles, renderNotices } from './distribution-notices.mjs';

async function fixture(run) {
  const directory = await mkdtemp(join(tmpdir(), 'nb-release-'));
  try { await run(directory); } finally { await rm(directory, { recursive: true, force: true }); }
}
async function files(directory) {
  for (const [i, item] of inventory('0.1.0').entries()) {
    await writeFile(join(directory, item.filename), `package-${i}`);
    await writeFile(join(directory, `${item.filename}.sig`), Buffer.from('signature fixture').toString('base64'));
  }
}
test('el inventario vincula ocho formatos al commit y a sus bytes', async () => fixture(async directory => {
  await files(directory);
  const result = await manifest(directory, '0.1.0', 'a'.repeat(40));
  assert.equal(result.artifacts.length, 8);
  assert.equal(result.commit, 'a'.repeat(40));
  for (const item of result.artifacts) assert.deepEqual(
    { bytes: item.bytes, sha256: item.sha256 }, await digest(join(directory, item.filename)));
  await assert.rejects(manifest(directory, '../outside', 'a'.repeat(40)));
  await assert.rejects(manifest(directory, '0.1.0', 'branch'));
}));
test('un candidato incompleto o mezclado no genera un inventario publicable', async () => fixture(async directory => {
  await assert.rejects(manifest(directory, '0.1.0', 'a'.repeat(40)));
  await files(directory);
  await writeFile(join(directory, 'old-package.zip'), 'unexpected');
  await assert.rejects(manifest(directory, '0.1.0', 'a'.repeat(40)), /UNEXPECTED/);
}));
test('una firma vacía o demasiado grande no entra al inventario', async () => fixture(async directory => {
  await files(directory);
  const path = join(directory, `${inventory('0.1.0')[0].filename}.sig`);
  for (const data of ['', 'x'.repeat(4097), 'not base64!']) {
    await writeFile(path, data);
    await assert.rejects(manifest(directory, '0.1.0', 'a'.repeat(40)), /SIGNATURE/);
  }
}));
test('la selección del paquete rechaza resultados residuales ambiguos', async () => fixture(async directory => {
  await assert.rejects(findOne(directory, n => n.endsWith('.deb')));
  await writeFile(join(directory, 'one.deb'), 'one');
  assert.equal(await findOne(directory, n => n.endsWith('.deb')), join(directory, 'one.deb'));
  await writeFile(join(directory, 'two.deb'), 'two');
  await assert.rejects(findOne(directory, n => n.endsWith('.deb')));
}));
test('un enlace no se presenta como bytes de un paquete', { skip: process.platform === 'win32' }, async () => fixture(async directory => {
  const source = join(directory, 'source');
  await writeFile(source, 'bytes');
  const link = join(directory, 'link');
  await symlink(source, link);
  await assert.rejects(digest(link));
}));
test('los avisos conservan los textos íntegros y no incorporan rutas del compilador', async () => fixture(async directory => {
  await writeFile(join(directory, 'LICENSE'), 'Copyright Example\nPermission granted.\n');
  const files = await licenseFiles(directory);
  const rendered = renderNotices([{ name: 'example 1.0', license: 'MIT', files }]);
  assert.ok(rendered.includes('Copyright Example\nPermission granted.\n'));
  assert.ok(rendered.includes('example 1.0'));
  assert.ok(!rendered.includes(directory));
  await assert.rejects(licenseFiles(directory, '../outside'));
}));

import { updaterManifest } from './updater-manifest.mjs';
test('el canal de actualización conserva firmas y selecciona el formato instalado de cada sistema', async () => fixture(async directory => {
  await files(directory);
  const release=await manifest(directory,'0.1.0','a'.repeat(40));
  const feed=updaterManifest(release);
  assert.deepEqual(Object.keys(feed.platforms), ['linux-x86_64-deb','linux-x86_64-rpm','linux-x86_64-appimage','windows-x86_64-nsis','windows-x86_64-msi','darwin-aarch64-app']);
  assert.equal(feed.platforms['linux-x86_64-deb'].signature, release.artifacts.find(item=>item.format==='deb').signature);
  assert.ok(feed.platforms['darwin-aarch64-app'].url.endsWith('.app.tar.gz'));
  assert.throws(()=>updaterManifest({...release,repository:'attacker/repo'}));
  assert.throws(()=>updaterManifest({...release,tag:'v0.2.0'}));
  assert.throws(()=>updaterManifest({...release,artifacts:release.artifacts.slice(1)}));
  const mixed=structuredClone(release);mixed.artifacts[0].filename='old.tar.gz';
  assert.throws(()=>updaterManifest(mixed));
}));
