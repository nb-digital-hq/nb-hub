import { readFile, writeFile } from 'node:fs/promises';
import { createServer } from 'vite';
const server = await createServer({
  server: { middlewareMode: true },
  appType: 'custom',
  logLevel: 'silent'
});
let appearance;
try {
  appearance = await server.ssrLoadModule('/src/appearance.ts');
} finally {
  await server.close();
}
const rule = (selector, id, high = false) =>
  `${selector} {\n${Object.entries(
    appearance.themePalette(
      appearance.THEMES.find((theme) => theme.id === id),
      high
    )
  )
    .map(([key, value]) => `  ${key}: ${value};`)
    .join('\n')}\n}`;
const content =
  '/* Generado desde temas_suite.json por scripts/generate-material.mjs; no editar a mano. */\n\n' +
  [
    rule(':root', appearance.DARK_THEME),
    ...[appearance.DARK_THEME, appearance.LIGHT_THEME].flatMap((id) =>
      [false, true].map((high) =>
        rule(`:root[data-theme-id="${id}"][data-contrast="${high ? 'high' : 'normal'}"]`, id, high)
      )
    )
  ].join('\n\n') +
  '\n';
const path = new URL('../src/palettes.css', import.meta.url);
if (process.argv.includes('--check')) {
  if ((await readFile(path, 'utf8')) !== content) throw new Error('SUITE_PALETTE_DRIFT');
  console.log('Paletas de fábrica: colores canónicos y roles secundarios al día.');
} else {
  await writeFile(path, content);
  console.log('Paletas de fábrica generadas desde el catálogo.');
}
