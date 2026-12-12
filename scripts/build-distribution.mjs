import { mkdir, copyFile, chmod, access, lstat, open, unlink, writeFile } from 'node:fs/promises';
import { resolve, basename } from 'node:path';
import { runCommand } from './run-command.mjs';
import { root, targets, version, inventory, findOne } from './release-layout.mjs';
import { generateNotices } from './distribution-notices.mjs';

function run(command, args, options = {}) {
  const result = runCommand(command, args, { cwd: root, stdio: 'inherit', ...options });
  if (result.error || result.status !== 0) throw new Error('DISTRIBUTION_BUILD_FAILED');
  return result.stdout;
}
const target = targets[process.platform];
const debOnly = process.argv.length === 3 && process.argv[2] === '--deb-only' && process.platform === 'linux';
if (process.argv.length !== 2 && !debOnly) throw new Error('USAGE: build-distribution.mjs [--deb-only]');
if (!target || (process.platform === 'darwin' ? process.arch !== 'arm64' : process.arch !== 'x64')) {
  throw new Error('DISTRIBUTION_TARGET_UNSUPPORTED');
}
const actual = run('rustc', ['--print', 'host-tuple'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] }).trim();
if (actual !== target.triple) throw new Error('DISTRIBUTION_NATIVE_TARGET_REQUIRED');
const v = await version();
const output = resolve(root, 'target/distribution', process.platform);
const sidecars = resolve(root, 'apps/desktop/src-tauri/binaries');
const buildRoot = resolve(root, process.env.CARGO_TARGET_DIR ?? 'target');
const release = resolve(buildRoot, 'release');
// No mezclar resultados de candidatos distintos ni dar por nuevo un archivo residual.
try { await access(output); throw new Error('DISTRIBUTION_OUTPUT_EXISTS'); }
catch (error) { if (error.code !== 'ENOENT') throw error; }
try { await access(resolve(release, 'bundle')); throw new Error('DISTRIBUTION_BUNDLES_EXIST'); }
catch (error) { if (error.code !== 'ENOENT') throw error; }
await mkdir(output, { recursive: true });
await mkdir(sidecars, { recursive: true });
await writeFile(resolve(sidecars, 'THIRD_PARTY_NOTICES.txt'), await generateNotices(actual));
run('cargo', ['build', '--release', '--locked', '-p', 'nb-service', '-p', 'nbctl']);
const suffix = process.platform === 'win32' ? '.exe' : '';
for (const name of ['nb-service', 'nbctl']) {
  const source = resolve(release, name + suffix);
  if (!(await lstat(source)).isFile()) throw new Error('DISTRIBUTION_SIDECAR_INVALID');
  await copyFile(source, resolve(sidecars, `${name}-${target.triple}${suffix}`));
  if (process.platform !== 'win32') await chmod(resolve(sidecars, `${name}-${target.triple}`), 0o755);
}
const env = { ...process.env, CARGO_TARGET_DIR: buildRoot, APPIMAGE_EXTRACT_AND_RUN: '1' };
run('pnpm', ['--dir', 'apps/desktop', 'tauri', 'build', '--ci', '--config',
  'src-tauri/tauri.distribution.conf.json', '--bundles', ...(debOnly ? ['deb'] : target.bundles), '--', '--locked'], { env });
const bundles = resolve(release, 'bundle');
const platform = { linux: 'linux', win32: 'windows', darwin: 'macos' }[process.platform];
for (const item of inventory(v).filter(a => a.platform === platform && (!debOnly || ['deb', 'tar-gz'].includes(a.format)))) {
  const destination = resolve(output, item.filename);
  if (item.format === 'tar-gz') {
    const deb = await findOne(resolve(bundles, 'deb'), n => n.endsWith('.deb'));
    const extracted = resolve(output, 'extracted-deb');
    await mkdir(extracted);
    const payload = resolve(output, 'data.tar.gz');
    const file = await open(payload, 'wx', 0o600);
    try { run('ar', ['p', deb, 'data.tar.gz'], { stdio: ['ignore', file.fd, 'inherit'] }); }
    finally { await file.close(); }
    run('tar', ['-xzf', payload, '-C', extracted]);
    await unlink(payload);
    for (const name of ['nb-hub', 'nb-service', 'nbctl']) await access(resolve(extracted, 'usr/bin', name));
    await writeFile(resolve(extracted, 'usr/bin/nb-hub.portable'), 'NB_HUB_PORTABLE_V1\n', { flag: 'wx', mode: 0o644 });
    run('tar', ['-czf', destination, '--owner=0', '--group=0', '-C', extracted, 'usr']);
  } else if (item.format === 'app-tar-gz') {
    const app = resolve(bundles, 'macos/NB Hub.app');
    for (const name of ['nb-hub', 'nb-service', 'nbctl']) await access(resolve(app, 'Contents/MacOS', name));
    run('tar', ['-czf', destination, '-C', resolve(bundles, 'macos'), basename(app)]);
  } else {
    const extension = { deb: '.deb', rpm: '.rpm', appimage: '.AppImage', nsis: '-setup.exe', msi: '.msi', dmg: '.dmg' }[item.format];
    const directory = { deb: 'deb', rpm: 'rpm', appimage: 'appimage', nsis: 'nsis', msi: 'msi', dmg: 'dmg' }[item.format];
    await copyFile(await findOne(resolve(bundles, directory), n => n.endsWith(extension)), destination);
  }
}
console.log(`Candidato ${v}: paquetes nativos preparados${debOnly ? ' (solo deb/tar, inventario incompleto)' : ''}; aún sin publicación ni firma editorial.`);
