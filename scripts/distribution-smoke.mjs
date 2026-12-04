import { access, mkdir, readFile } from 'node:fs/promises';
import { resolve, join } from 'node:path';
import { runCommand } from './run-command.mjs';
import { root, inventory, version } from './release-layout.mjs';

const v = await version();
const output = resolve(root, 'target/distribution', process.platform);
const buildRoot = resolve(root, process.env.CARGO_TARGET_DIR ?? 'target');
let binaries;
if (process.platform === 'linux') binaries = resolve(output, 'extracted-deb/usr/bin');
else if (process.platform === 'darwin') binaries = resolve(buildRoot, 'release/bundle/macos/NB Hub.app/Contents/MacOS');
else if (process.platform === 'win32') {
  // Instalación de CI en una carpeta propia, sin ejecutar la interfaz personal.
  binaries = resolve(root, 'target/qa-distribution-installed');
  await mkdir(binaries, { recursive: true });
  const setup = inventory(v).find(a => a.format === 'nsis').filename;
  const result = runCommand(resolve(output, setup), ['/S', `/D=${binaries}`], { cwd: root, stdio: 'inherit' });
  if (result.error || result.status !== 0) throw new Error('DISTRIBUTION_INSTALL_FAILED');
} else throw new Error('DISTRIBUTION_TARGET_UNSUPPORTED');
const suffix = process.platform === 'win32' ? '.exe' : '';
for (const name of ['nb-hub', 'nb-service', 'nbctl']) await access(join(binaries, name + suffix));
const resources = process.platform === 'linux' ? resolve(output, 'extracted-deb/usr/lib/NB Hub')
  : process.platform === 'darwin' ? resolve(binaries, '../Resources') : binaries;
for (const file of ['LICENSE', 'THIRD-PARTY-NOTICES.md', 'THIRD_PARTY_NOTICES.txt']) await access(join(resources, file));
const notices = await readFile(join(resources, 'THIRD_PARTY_NOTICES.txt'), 'utf8');
if (!notices.includes('svelte ') || !notices.includes('tauri ') || !notices.includes('TEXTOS INTEGROS')) {
  throw new Error('DISTRIBUTION_NOTICES_MISSING');
}
for (const command of ['ping', 'capabilities', 'host-check']) {
  const result = runCommand(join(binaries, 'nbctl' + suffix), [command], { cwd: binaries, encoding: 'utf8', timeout: 120000 });
  if (result.error || result.status !== 0) throw new Error('DISTRIBUTION_CONSUMER_FAILED');
  const value = JSON.parse(result.stdout.trim());
  if ((command === 'ping' && value.type !== 'pong') ||
      (command === 'capabilities' && (value.type !== 'capabilities' || value.capabilities.length !== 0)) ||
      (command === 'host-check' && !['authentication', 'permissions', 'renewal', 'revocation'].every(key => value[key] === true))) {
    throw new Error('DISTRIBUTION_CONTRACT_FAILED');
  }
  console.log(`Paquete nativo: ${command} comprobado con su servicio vecino.`);
}
