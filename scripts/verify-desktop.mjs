import { runCommand } from './run-command.mjs';
import { resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
const root = fileURLToPath(new URL('../', import.meta.url));
const checks = [
  [
    'pnpm',
    [
      '--dir',
      'apps/desktop',
      'exec',
      'prettier',
      '--check',
      'src',
      'vite.config.ts',
      'svelte.config.js',
      'index.html',
      'tsconfig.json',
      'package.json'
    ]
  ],
  ['pnpm', ['--dir', 'apps/desktop', 'check:palettes']],
  ['pnpm', ['--dir', 'apps/desktop', 'check']],
  ['pnpm', ['--dir', 'apps/desktop', 'test']],
  ['pnpm', ['--dir', 'apps/desktop', 'build']],
  [process.execPath, ['scripts/check-visual-assets.mjs']],
  ['cargo', ['fmt', '--manifest-path', 'apps/desktop/src-tauri/Cargo.toml', '--', '--check']],
  [
    'cargo',
    [
      'clippy',
      '--locked',
      '--manifest-path',
      'apps/desktop/src-tauri/Cargo.toml',
      '--all-targets',
      '--all-features',
      '--',
      '-D',
      'warnings'
    ]
  ],
  [
    'cargo',
    ['test', '--locked', '--manifest-path', 'apps/desktop/src-tauri/Cargo.toml', '--all-features']
  ]
];
for (const [command, args] of checks) {
  console.log(`\n> ${command} ${args.join(' ')}`);
  const result = runCommand(command, args, {
    cwd: root,
    stdio: 'inherit',
    env: { ...process.env, CARGO_TARGET_DIR: resolve(root, process.env.CARGO_TARGET_DIR ?? 'target') }
  });
  if (result.error) console.error(`COMMAND_START_FAILED: ${result.error.code ?? 'UNKNOWN'}`);
  if (result.error || result.status !== 0) process.exit(result.status ?? 1);
}
