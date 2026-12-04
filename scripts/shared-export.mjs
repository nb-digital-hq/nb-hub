import { mkdir, readFile, readdir, writeFile } from 'node:fs/promises';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { digest, inventoryId, manifestName, verifyBundle } from './verify-shared.mjs';

const root = fileURLToPath(new URL('../', import.meta.url));

async function canonicalText(path) {
  return Buffer.from((await readFile(path, 'utf8')).replace(/\r\n/g, '\n'));
}

async function sourceFiles(directory, prefix) {
  const result = [];
  for (const entry of await readdir(directory, { withFileTypes: true })) {
    if (entry.isSymbolicLink()) throw new Error('SOURCE_SYMLINK_REJECTED');
    if (entry.isDirectory()) result.push(...await sourceFiles(resolve(directory, entry.name), prefix + entry.name + '/'));
    else if (entry.isFile() && entry.name.endsWith('.rs')) result.push(prefix + entry.name);
    else throw new Error('UNEXPECTED_SHARED_SOURCE');
  }
  return result;
}

export async function expectedBundle() {
  const files = new Map();
  const workspace = (await canonicalText(resolve(root, 'Cargo.toml'))).toString('utf8');
  if (!/^members = \[[^\n]+\]$/m.test(workspace)) throw new Error('WORKSPACE_MEMBERS_FORMAT_CHANGED');
  files.set('Cargo.toml', Buffer.from(workspace.replace(/^members = \[[^\n]+\]$/m,
    'members = ["crates/nb-protocol", "crates/nb-capability"]')));
  files.set('LICENSE', await canonicalText(resolve(root, 'LICENSE')));
  files.set('verify.mjs', await canonicalText(resolve(root, 'scripts/verify-shared.mjs')));
  files.set('.gitignore', Buffer.from('/target/\n/Cargo.lock\n'));
  files.set('.gitattributes', Buffer.from('* text eol=lf\n'));
  files.set('rustfmt.toml', Buffer.from('edition = "2024"\nmax_width = 100\n'));
  files.set('README.md', Buffer.from('# Bibliotecas NB compartidas\n\n' +
    'Exportación reproducible de nb-protocol y nb-capability desde NB Hub.\n' +
    'Fuente canónica: nb-hub-workspace. Licencia: Apache 2.0, incluida en LICENSE.\n\n' +
    'No editar estos archivos manualmente. Regenerar desde scripts/shared-export.mjs\n' +
    'del proyecto canónico y revisar el cambio del bundle_id.\n\n' +
    'Verificar desde cualquier carpeta con node <ruta-del-bundle>/verify.mjs.\n' +
    'No requiere el checkout de Hub para verificar o compilar sus dependencias.\n' +
    'La aplicación consumidora fija sus versiones resueltas en su propio Cargo.lock.\n' +
    'Cargo.lock y target locales son salidas de desarrollo excluidas del sello.\n\n' +
    'El manifiesto detecta deriva y corrupción; no es una firma ni prueba de procedencia.\n'));
  for (const name of ['nb-protocol', 'nb-capability']) {
    const base = `crates/${name}/`;
    for (const file of [base + 'Cargo.toml', ...await sourceFiles(resolve(root, base, 'src'), base + 'src/')]) {
      files.set(file, await canonicalText(resolve(root, file)));
    }
  }
  const hashes = Object.fromEntries([...files].sort(([left], [right]) => left < right ? -1 : left > right ? 1 : 0)
    .map(([file, bytes]) => [file, digest(bytes)]));
  const manifest = { format: 1, source: 'nb-hub-workspace', license: 'Apache-2.0', bundle_id: inventoryId(hashes), files: hashes };
  files.set(manifestName, Buffer.from(JSON.stringify(manifest, null, 2) + '\n'));
  return { files, manifest };
}

export async function exportBundle(directory) {
  const expected = await expectedBundle();
  const destination = resolve(directory);
  // Un directorio existente siempre se rechaza: nunca sobrescribir una dependencia fijada.
  await mkdir(destination);
  for (const [file, bytes] of expected.files) {
    const path = resolve(destination, file);
    await mkdir(dirname(path), { recursive: true });
    await writeFile(path, bytes, { flag: 'wx' });
  }
  await verifyBundle(destination);
  return expected.manifest;
}

export async function checkBundle(directory) {
  const actual = await verifyBundle(directory);
  const expected = await expectedBundle();
  if (actual.bundle_id !== expected.manifest.bundle_id) throw new Error('BUNDLE_DIFFERS_FROM_CANONICAL_SOURCE');
  return actual;
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  const [operation, destination, extra] = process.argv.slice(2);
  try {
    if (!destination || extra || !['--output', '--check'].includes(operation)) {
      throw new Error('USAGE: shared-export.mjs <--output|--check> <directory>');
    }
    const manifest = operation === '--output' ? await exportBundle(destination) : await checkBundle(destination);
    console.log(`Bibliotecas compartidas: ${manifest.bundle_id}`);
  } catch (error) {
    console.error(error instanceof Error ? error.message : 'BUNDLE_EXPORT_ERROR');
    process.exitCode = 1;
  }
}
