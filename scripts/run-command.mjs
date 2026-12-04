import { spawnSync } from 'node:child_process';

// Node no ejecuta los shims .cmd de pnpm mediante CreateProcess. Solo esta
// herramienta fija usa cmd; Cargo, Node y los binarios conservan argumentos directos.
export function runCommand(command, args, options) {
  if (process.platform === 'win32' && command === 'pnpm') {
    if (args.some(arg => !/^[A-Za-z0-9_./:@=-]+$/.test(arg))) {
      throw new Error('UNSAFE_PNPM_SCRIPT_ARGUMENT');
    }
    return spawnSync('cmd.exe', ['/d', '/s', '/c', 'pnpm', ...args], options);
  }
  return spawnSync(command, args, options);
}
