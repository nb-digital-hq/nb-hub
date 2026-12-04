import assert from 'node:assert/strict';
import {readFile, readdir} from 'node:fs/promises';
import {resolve} from 'node:path';
import {fileURLToPath} from 'node:url';
const root=fileURLToPath(new URL('../',import.meta.url));
const app=resolve(root,'apps/desktop');
// Las cinco familias se sirven como archivos locales originales, con ambos subconjuntos.
for (const [family, weights] of [['inter',[400,500,600,700]],['fira-sans',[400,500,600,700]],['ibm-plex-sans',[400,500,600,700]],['atkinson-hyperlegible',[400,700]],['source-sans-3',[400,500,600,700]]]) {
 for (const weight of weights) for (const subset of ['latin','latin-ext']) {
  const file = `${family}-${weight}-${subset}.woff2`;
  const source = await readFile(resolve(app,'public/fuentes',file));
  assert.equal(source.subarray(0,4).toString(),'wOF2');
  assert.deepEqual(await readFile(resolve(app,'dist/fuentes',file)), source);
 }
}
assert.deepEqual(await readFile(resolve(app,'dist/fuentes/LICENCIAS.md')), await readFile(resolve(app,'public/fuentes/LICENCIAS.md')));
for(const name of ['NB_Hub.svg','NB_Sound.svg','NB_Books.svg','NB_SelfCare.svg','NB_Capital.svg','NB_Vault.svg','NB_Memory.svg']) {
 const source=await readFile(resolve(app,'public/icons',name));
 assert.deepEqual(await readFile(resolve(app,'dist/icons',name)),source);
 assert.ok(source.toString().startsWith('<svg'));
}
assert.deepEqual(await readFile(resolve(app,'src-tauri/icons/mark.svg')),await readFile(resolve(app,'public/icons/NB_Hub.svg')));
for(const name of (await readdir(resolve(app,'src'))).filter(name=>name.endsWith('.svelte'))) {
 assert.equal(/\p{Extended_Pictographic}/u.test(await readFile(resolve(app,'src',name),'utf8')),false,`Pictograma Unicode: ${name}`);
}
console.log('Recursos visuales: siete SVG oficiales, cinco familias WOFF2 originales y sus licencias incluidos; sin pictogramas Unicode.');
