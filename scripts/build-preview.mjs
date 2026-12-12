import { runCommand } from './run-command.mjs';
import { mkdir, copyFile, rename } from 'node:fs/promises';
import { fileURLToPath } from 'node:url';
import { resolve } from 'node:path';
const root = fileURLToPath(new URL('../', import.meta.url));
const output = resolve(root, 'target/preview');
const buildRoot = resolve(root, process.env.CARGO_TARGET_DIR ?? 'target');
const run = (command, args, env = {}) => {
  const result = runCommand(command, args, {
    cwd: root,
    stdio: 'inherit',
    env: { ...process.env, ...env }
  });
  if (result.error || result.status !== 0) throw new Error('PREVIEW_BUILD_FAILED');
};
run('pnpm', ['--dir', 'apps/desktop', 'build']);
run(
  'cargo',
  [
    'build',
    '--locked',
    '--manifest-path',
    'apps/desktop/src-tauri/Cargo.toml',
    '--features',
    'custom-protocol'
  ],
  { CARGO_TARGET_DIR: buildRoot }
);
run('cargo', ['build', '--locked', '-p', 'nb-service', '-p', 'nbctl'], { CARGO_TARGET_DIR: buildRoot });
await mkdir(output, { recursive: true });
for (const [source, target] of [
  ['nb-hub-desktop', 'nb-hub'],
  ['nb-service', 'nb-service'],
  ['nbctl', 'nbctl']
]) {
  const suffix = process.platform === 'win32' ? '.exe' : '';
  const binary = resolve(buildRoot, 'debug', source + suffix);
  const staging = resolve(output, target + suffix + '.new');
  if (process.platform === 'linux') run('strip', ['--strip-debug', '-o', staging, binary]);
  else await copyFile(binary, staging);
  await rename(staging, resolve(output, target + suffix));
}
console.log('Vista previa nativa en target/preview. El frontend está integrado; no necesita Vite.');
