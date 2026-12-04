import { readFile, writeFile, readdir, stat, mkdir } from 'node:fs/promises';
import { resolve, dirname, relative, isAbsolute } from 'node:path';
import { createHash } from 'node:crypto';
import { pathToFileURL } from 'node:url';
import { root } from './release-layout.mjs';
import { runCommand } from './run-command.mjs';

export async function licenseFiles(directory, explicit) {
  const found = [];
  const exact = explicit ? resolve(directory, explicit) : null;
  if (exact && (relative(directory, exact).startsWith('..') || isAbsolute(relative(directory, exact)))) {
    throw new Error('LICENSE_FILE_OUTSIDE_PACKAGE');
  }
  async function visit(path, depth) {
    for (const entry of await readdir(path, { withFileTypes: true })) {
      const child = resolve(path, entry.name);
      if (entry.isDirectory() && depth < 3 && !['.git', 'target', 'node_modules'].includes(entry.name)) {
        await visit(child, depth + 1);
      } else if (entry.isFile() && (child === exact || /^(licen[cs]e|copying|notice|third.party.notices)([._-]|$)/i.test(entry.name))) {
        if ((await stat(child)).size > 2 * 1024 * 1024) throw new Error('LICENSE_FILE_TOO_LARGE');
        const text = await readFile(child, 'utf8');
        if (text.trim()) found.push({ name: relative(directory, child).replaceAll('\\', '/'), text });
      }
    }
  }
  await visit(directory, 0);
  if (exact && !found.some(file => resolve(directory, file.name) === exact)) throw new Error('LICENSE_FILE_MISSING');
  return found.sort((a, b) => a.name.localeCompare(b.name));
}

export function renderNotices(components) {
  const texts = new Map();
  const references = components.sort((a, b) => a.name.localeCompare(b.name)).map(component => {
    const references = component.files.map(file => {
      const hash = createHash('sha256').update(file.text).digest('hex');
      texts.set(hash, file.text);
      return `  ${file.name}: SHA-256 ${hash}`;
    });
    return `${component.name}\nLicencia declarada: ${component.license}\n${component.source ? `Fuente: ${component.source}\n` : ''}${references.join('\n')}`;
  });
  return 'NB Hub: avisos de terceros\n\n' +
    'Estos textos pertenecen a sus componentes y no cambian la licencia Apache-2.0 de Hub.\n' +
    'El inventario incluye dependencias resueltas para la compilación; puede contener componentes de desarrollo.\n\n' +
    references.join('\n\n') + '\n\nTEXTOS INTEGROS\n\n' +
    [...texts].map(([hash, text]) => `SHA-256 ${hash}\n${text}`).join('\n\n');
}

function metadata(manifest, triple) {
  const result = runCommand('cargo', ['metadata', '--locked', '--format-version', '1', '--filter-platform', triple,
    '--manifest-path', manifest], { cwd: root, encoding: 'utf8', maxBuffer: 32 * 1024 * 1024 });
  if (result.error || result.status !== 0) throw new Error('LICENSE_METADATA_UNAVAILABLE');
  return JSON.parse(result.stdout).packages;
}

export async function generateNotices(triple) {
  const unique = new Map();
  for (const manifest of ['Cargo.toml', 'apps/desktop/src-tauri/Cargo.toml']) {
    for (const pkg of metadata(manifest, triple)) if (pkg.source) unique.set(`${pkg.name} ${pkg.version}`, pkg);
  }
  const components = [];
  const overrides = JSON.parse(await readFile(resolve(root, 'distribution/license-overrides.json'), 'utf8'));
  for (const [name, pkg] of unique) {
    if (!pkg.license && !pkg.license_file) throw new Error('LICENSE_DECLARATION_MISSING');
    const files = await licenseFiles(dirname(pkg.manifest_path), pkg.license_file);
    const override = overrides[name];
    if (!files.length && override) {
      if (!/^[a-zA-Z0-9._-]+$/.test(override.file)) throw new Error('LICENSE_OVERRIDE_INVALID');
      const text = await readFile(resolve(root, 'distribution/licenses', override.file), 'utf8');
      if (createHash('sha256').update(text).digest('hex') !== override.sha256) throw new Error('LICENSE_OVERRIDE_ALTERED');
      files.push({ name: override.file, text });
    }
    if (!files.length) throw new Error(`LICENSE_TEXT_MISSING: ${name}`);
    components.push({ name, license: pkg.license ?? 'license-file',
      source: override?.source ?? `https://crates.io/api/v1/crates/${pkg.name}/${pkg.version}/download`, files });
  }
  for (const name of ['svelte', '@tauri-apps/api', '@ktibow/material-color-utilities-nightly']) {
    const directory = resolve(root, 'apps/desktop/node_modules', name);
    const pkg = JSON.parse(await readFile(resolve(directory, 'package.json'), 'utf8'));
    const files = await licenseFiles(directory);
    if (!files.length) throw new Error(`LICENSE_TEXT_MISSING: ${name}`);
    components.push({ name: `${name} ${pkg.version}`, license: pkg.license,
      source: `https://www.npmjs.com/package/${name}/v/${pkg.version}`, files });
  }
  components.push({ name: 'Inter; Fira Sans; IBM Plex Sans; Atkinson Hyperlegible; Source Sans 3',
    license: 'OFL-1.1', source: 'Bundled font provenance in fuentes/LICENCIAS.md',
    files: [{ name: 'fuentes/LICENCIAS.md', text: await readFile(resolve(root, 'apps/desktop/public/fuentes/LICENCIAS.md'), 'utf8') }] });
  return renderNotices(components);
}
if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  const result = runCommand('rustc', ['--print', 'host-tuple'], { cwd: root, encoding: 'utf8' });
  if (result.status !== 0) throw new Error('LICENSE_TARGET_UNAVAILABLE');
  const directory = resolve(root, 'apps/desktop/src-tauri/binaries');
  await mkdir(directory, { recursive: true });
  await writeFile(resolve(directory, 'THIRD_PARTY_NOTICES.txt'), await generateNotices(result.stdout.trim()));
  console.log('Textos de licencias de terceros generados sin rutas de la máquina.');
}
