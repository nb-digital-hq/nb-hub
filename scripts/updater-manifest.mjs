import { inventory } from './release-layout.mjs';

// Solo se llama después de comprobar el inventario editorial y todos sus paquetes.
export function updaterManifest(release) {
  if (release?.schema !== 1 || release.product !== 'nb.hub' || release.repository !== 'nb-digital-hq/nb-hub' ||
      !/^(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)$/.test(release.version) || release.tag !== `v${release.version}` ||
      !/^[a-f0-9]{40}$/.test(release.commit) || !Array.isArray(release.artifacts) || release.artifacts.length !== 8) {
    throw new Error('UPDATER_RELEASE_INVALID');
  }
  const artifacts = new Map();
  for (const expected of inventory(release.version)) {
    const matches = release.artifacts.filter(item => item.format === expected.format);
    const item = matches[0];
    if (matches.length !== 1 || item.filename !== expected.filename || item.platform !== expected.platform || item.architecture !== expected.architecture ||
        typeof item.signature !== 'string' || !/^[A-Za-z0-9+/]+={0,2}$/.test(item.signature) || item.signature.length > 4096) {
      throw new Error('UPDATER_ARTIFACT_INVALID');
    }
    artifacts.set(item.format, item);
  }
  const platforms = {};
  for (const [target, format] of [
    ['linux-x86_64-deb', 'deb'], ['linux-x86_64-rpm','rpm'], ['linux-x86_64-appimage','appimage'],
    ['windows-x86_64-nsis','nsis'], ['windows-x86_64-msi','msi'], ['darwin-aarch64-app','app-tar-gz']
  ]) {
    const item = artifacts.get(format);
    platforms[target] = {
      signature: item.signature,
      url: `https://github.com/${release.repository}/releases/download/${release.tag}/${item.filename}`
    };
  }
  return {version:release.version, notes:`NB Hub ${release.version}`, platforms};
}
