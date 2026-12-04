import { resolve } from 'node:path';
import { readFile, writeFile } from 'node:fs/promises';
import { root, version, inventory } from './release-layout.mjs';
import { updaterManifest } from './updater-manifest.mjs';
import { manifest } from './release-manifest.mjs';
import { runCommand } from './run-command.mjs';

if (process.argv.length !== 3 || !process.env.TAURI_SIGNING_PRIVATE_KEY) throw new Error('RELEASE_SIGNING_NOT_CONFIGURED');
const directory = resolve(process.argv[2]);
const v = await version();
const commit = runCommand('git', ['rev-parse', 'HEAD'], { cwd: root, encoding: 'utf8' });
if (commit.status !== 0) throw new Error('RELEASE_COMMIT_UNAVAILABLE');
const env = { ...process.env, TAURI_SIGNING_PRIVATE_KEY_PASSWORD: '' };
function sign(file) {
  // La herramienta de firma no hereda stdout: ninguna clave puede aparecer en el log.
  const result = runCommand('pnpm', ['--dir', 'apps/desktop', 'tauri', 'signer', 'sign',
    '--app-version', v, file], { cwd: root, env, stdio: 'ignore' });
  if (result.error || result.status !== 0) throw new Error('RELEASE_SIGNING_FAILED');
}
for (const item of inventory(v)) sign(resolve(directory, item.filename));
const path = resolve(directory, 'hub-release.json');
await writeFile(path, JSON.stringify(await manifest(directory, v, commit.stdout.trim()), null, 2) + '\n', { flag: 'wx' });
sign(path);
// El anclaje compilado verifica inventario y todos los archivos antes del borrador.
const executable = resolve(root, process.env.CARGO_TARGET_DIR ?? 'target', 'release',
  process.platform === 'win32' ? 'nbctl.exe' : 'nbctl');
const verified = runCommand(executable, ['hub-release', 'verify', path, `${path}.sig`, directory],
  { cwd: root, stdio: 'inherit', env: { ...process.env, TAURI_SIGNING_PRIVATE_KEY: '', TAURI_SIGNING_PRIVATE_KEY_PASSWORD: '' } });
if (verified.error || verified.status !== 0) throw new Error('RELEASE_VERIFICATION_FAILED');
const release = JSON.parse(await readFile(path, 'utf8'));
await writeFile(resolve(directory, 'hub-update.json'), JSON.stringify(updaterManifest(release), null, 2) + '\n', {flag:'wx'});
console.log('Firma editorial y ocho paquetes verificados con el anclaje independiente de Hub.');
