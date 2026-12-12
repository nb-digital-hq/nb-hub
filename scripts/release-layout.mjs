import { readFile, lstat, readdir } from 'node:fs/promises';
import { createReadStream } from 'node:fs';
import { createHash } from 'node:crypto';
import { resolve, join } from 'node:path';
import { fileURLToPath } from 'node:url';

export const root = fileURLToPath(new URL('../', import.meta.url));
export const targets = {
  linux: { triple: 'x86_64-unknown-linux-gnu', arch: 'x86_64', bundles: ['deb', 'rpm', 'appimage'] },
  win32: { triple: 'x86_64-pc-windows-msvc', arch: 'x86_64', bundles: ['nsis', 'msi'] },
  darwin: { triple: 'aarch64-apple-darwin', arch: 'aarch64', bundles: ['app', 'dmg'] }
};

export async function version() {
  const config = JSON.parse(await readFile(resolve(root, 'apps/desktop/src-tauri/tauri.conf.json'), 'utf8'));
  if (!/^(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)$/.test(config.version)) throw new Error('RELEASE_VERSION_INVALID');
  const frontend = JSON.parse(await readFile(resolve(root, 'apps/desktop/package.json'), 'utf8'));
  const cargo = await readFile(resolve(root, 'apps/desktop/src-tauri/Cargo.toml'), 'utf8');
  const packageSection = cargo.split('[package]')[1]?.split(/^\[/m)[0];
  const cargoVersion = packageSection?.match(/^version\s*=\s*"([^"]+)"\s*$/m)?.[1];
  if (frontend.version !== config.version || cargoVersion !== config.version) {
    throw new Error('RELEASE_VERSION_MISMATCH');
  }
  return config.version;
}

export function inventory(v) {
  return [
    ['linux', 'x86_64', 'tar-gz', `NB.Hub_${v}_amd64.tar.gz`],
    ['linux', 'x86_64', 'deb', `NB.Hub_${v}_amd64.deb`],
    ['linux', 'x86_64', 'rpm', `NB.Hub-${v}-1.x86_64.rpm`],
    ['linux', 'x86_64', 'appimage', `NB.Hub_${v}_amd64.AppImage`],
    ['windows', 'x86_64', 'nsis', `NB.Hub_${v}_x64-setup.exe`],
    ['windows', 'x86_64', 'msi', `NB.Hub_${v}_x64_en-US.msi`],
    ['macos', 'aarch64', 'app-tar-gz', `NB.Hub_${v}_aarch64.app.tar.gz`],
    ['macos', 'aarch64', 'dmg', `NB.Hub_${v}_aarch64.dmg`]
  ].map(([platform, architecture, format, filename]) => ({ platform, architecture, format, filename }));
}

export async function digest(path) {
  const info = await lstat(path);
  if (!info.isFile() || info.size === 0 || info.size > 1024 * 1024 * 1024) {
    throw new Error('RELEASE_FILE_INVALID');
  }
  const hash = createHash('sha256');
  for await (const chunk of createReadStream(path)) hash.update(chunk);
  return { bytes: info.size, sha256: hash.digest('hex') };
}

export async function findOne(directory, predicate) {
  const matches = (await readdir(directory, { withFileTypes: true }))
    .filter(entry => entry.isFile() && predicate(entry.name))
    .map(entry => join(directory, entry.name));
  if (matches.length !== 1) throw new Error('RELEASE_ARTIFACT_AMBIGUOUS');
  return matches[0];
}
