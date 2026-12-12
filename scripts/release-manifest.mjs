import { readFile, writeFile, lstat, readdir } from 'node:fs/promises';
import { resolve } from 'node:path';
import { runCommand } from './run-command.mjs';
import { root, version, inventory, digest } from './release-layout.mjs';
import { pathToFileURL } from 'node:url';

// Solo un inventario cerrado de paquetes compilados puede convertirse en una release.
export async function manifest(directory, v, commit) {
  if (!/^(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)$/.test(v) || !/^[a-f0-9]{40}$/.test(commit)) {
    throw new Error('RELEASE_IDENTITY_INVALID');
  }
  if (!(await lstat(directory)).isDirectory()) throw new Error('RELEASE_DIRECTORY_INVALID');
  const expected = inventory(v);
  const allowed = new Set(expected.flatMap(a => [a.filename, `${a.filename}.sig`]));
  for (const name of await readdir(directory)) {
    if (!allowed.has(name)) throw new Error('RELEASE_UNEXPECTED_FILE');
  }
  const artifacts = [];
  for (const item of expected) {
    const proofPath = resolve(directory, `${item.filename}.sig`);
    const info = await lstat(proofPath);
    if (!info.isFile() || info.size === 0 || info.size > 4096) throw new Error('RELEASE_SIGNATURE_INVALID');
    const signature = (await readFile(proofPath, 'utf8')).trim();
    if (!/^[A-Za-z0-9+/]+={0,2}$/.test(signature)) throw new Error('RELEASE_SIGNATURE_INVALID');
    artifacts.push({ ...item, ...await digest(resolve(directory, item.filename)), signature });
  }
  return { schema: 1, product: 'nb.hub', repository: 'nb-digital-hq/nb-hub', version: v, tag: `v${v}`, commit, artifacts };
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  if (process.argv.length !== 3) throw new Error('USAGE: release-manifest.mjs directory');
  const v = await version();
  const result = runCommand('git', ['rev-parse', 'HEAD'], { cwd: root, encoding: 'utf8' });
  if (result.status !== 0) throw new Error('RELEASE_COMMIT_UNAVAILABLE');
  const directory = resolve(process.argv[2]);
  await writeFile(resolve(directory, 'hub-release.json'),
    JSON.stringify(await manifest(directory, v, result.stdout.trim()), null, 2) + '\n', { flag: 'wx' });
}
