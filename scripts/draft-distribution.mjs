import { readFile, writeFile, readdir, access } from 'node:fs/promises';
import { resolve } from 'node:path';
import { updaterManifest } from './updater-manifest.mjs';
import { root, version } from './release-layout.mjs';
import { runCommand } from './run-command.mjs';

const repository = 'nb-digital-hq/nb-hub';
function run(command, args, options = {}) {
  const result = runCommand(command, args, { cwd: root, encoding: 'utf8', ...options });
  if (result.error || result.status !== 0) throw new Error('RELEASE_DRAFT_FAILED');
  return result.stdout.trim();
}
if (process.argv.length !== 3) throw new Error('USAGE: draft-distribution.mjs directory');
const directory = resolve(process.argv[2]);
const v = await version();
const wire = JSON.parse(await readFile(resolve(directory, 'hub-release.json'), 'utf8'));
const commit = run('git', ['rev-parse', 'HEAD']);
if (wire.version !== v || wire.commit !== commit || wire.tag !== `v${v}`) throw new Error('RELEASE_SOURCE_MISMATCH');
const visibility = JSON.parse(run('gh', ['repo', 'view', repository, '--json', 'visibility']));
const isPrivate = visibility.visibility === 'PRIVATE';
if (!isPrivate && visibility.visibility !== 'PUBLIC') throw new Error('RELEASE_AUDIENCE_CHANGED');
// Revalidar inmediatamente antes de escribir en GitHub, sin heredar la clave de firma.
run(resolve(root, process.env.CARGO_TARGET_DIR ?? 'target', 'release',
  process.platform === 'win32' ? 'nbctl.exe' : 'nbctl'), ['hub-release', 'verify',
  resolve(directory, 'hub-release.json'), resolve(directory, 'hub-release.json.sig'), directory]);
const existing = runCommand('gh', ['release', 'view', `v${v}`, '--repo', repository, '--json', 'tagName'], { cwd: root, encoding: 'utf8' });
if (existing.status === 0) throw new Error('RELEASE_ALREADY_EXISTS');
const refs = run('git', ['ls-remote', '--tags', 'origin', `refs/tags/v${v}`, `refs/tags/v${v}^{}`]);
if (refs) {
  const lines = refs.split('\n');
  const peeled = lines.find(line => line.endsWith('^{}')) ?? lines[0];
  if (peeled.split(/\s+/)[0] !== commit) throw new Error('RELEASE_TAG_MISMATCH');
}
const feed = JSON.parse(await readFile(resolve(directory, 'hub-update.json'), 'utf8'));
if (JSON.stringify(feed) !== JSON.stringify(updaterManifest(wire))) throw new Error('RELEASE_UPDATE_FEED_MISMATCH');
const expected = new Set(['hub-release.json', 'hub-release.json.sig', 'hub-update.json',
  ...wire.artifacts.flatMap(a => [a.filename, `${a.filename}.sig`])]);
const names = await readdir(directory);
if (names.length !== expected.size || names.some(name => !expected.has(name))) throw new Error('RELEASE_DIRECTORY_INVALID');
for (const name of names) await access(resolve(directory, name));
const notes = resolve(root, 'target/release-notes.md');
await writeFile(notes, `NB Hub ${v}.\n\n` +
  'Incluye NB Hub, su servicio local supervisado y `nbctl` para verificación local. ' +
  'La firma editorial se verifica con el anclaje `distribution/hub.pub`.\n\n' +
  'La integración completa con NB Sound, los recursos locales y la instalación administrada están comprobados en Linux. ' +
  'Los paquetes de Windows y macOS se compilan y firman en CI sin haberse ejecutado en equipo físico real y no llevan firma comercial Authenticode/Developer ID ni notarización.\n' +
  'El tar de Linux necesita las bibliotecas GTK/WebKitGTK del sistema. ' +
  'La desinstalación conserva los datos de las aplicaciones.\n\n' +
  `Commit: ${commit}.\n`);
const createArgs = ['release', 'create', `v${v}`, '--repo', repository, '--target', commit,
  '--title', `NB Hub ${v}`, '--notes-file', notes];
if (isPrivate) createArgs.push('--draft', '--prerelease');
run('gh', createArgs);
run('gh', ['release', 'upload', `v${v}`, '--repo', repository, ...names.map(name => resolve(directory, name))]);
console.log(`Release v${v} publicada con inventario y ocho paquetes firmados.`);
