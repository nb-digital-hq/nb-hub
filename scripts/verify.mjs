import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';

const cwd = fileURLToPath(new URL('../', import.meta.url));
const checks = [
  [process.execPath, ['scripts/check-docs.mjs']],
  [process.execPath, ['scripts/check-source-docs.mjs']],
  [process.execPath, ['scripts/check-suite-icons.mjs']],
  [process.execPath, ['--test', 'scripts/docs-guard.test.mjs']],
  [process.execPath, ['--test', 'scripts/shared-export.test.mjs']],
  [process.execPath, ['--test', 'scripts/release.test.mjs']],
  ['cargo', ['fmt', '--all', '--', '--check']],
  ['cargo', ['clippy', '--locked', '--workspace', '--all-features', '--all-targets', '--', '-D', 'warnings']],
  ['cargo', ['test', '--locked', '--workspace', '--all-features']],
  ['cargo', ['build', '--locked', '--workspace', '--all-features']],
  [process.execPath, ['scripts/verify-desktop.mjs']],
];

for (const [command, args] of checks) {
  console.log(`\n> ${command} ${args.join(' ')}`);
  const result = spawnSync(command, args, { cwd, stdio: 'inherit', shell: false });
  if (result.error || result.status !== 0) {
    console.error('Verificación interrumpida: una comprobación falló.');
    process.exit(result.status ?? 1);
  }
}
