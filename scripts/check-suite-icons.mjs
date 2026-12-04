/** Impide divergencia entre geometrías revisadas, renderizador común y alias del Hub. */
import {readFile} from 'node:fs/promises';
import {createHash} from 'node:crypto';
import {resolve} from 'node:path';
import {ICONOS} from '../apps/desktop/src/iconos.ts';
const root=resolve(import.meta.dirname,'..');
const manifest=JSON.parse(await readFile(resolve(root,'distribution/suite-icons.json'),'utf8'));
for(const [file,expected]of Object.entries(manifest.files)){
 const body=await readFile(resolve(root,'apps/desktop/src',file));
 if(createHash('sha256').update(body).digest('hex')!==expected)throw Error(`SUITE_ICON_DRIFT: ${file}`);
}
for(const [name,expected] of Object.entries(manifest.logos)){
 const data=await readFile(resolve(root,'apps/desktop/public/icons',name));if(createHash('sha256').update(data).digest('hex')!==expected)throw Error(`SUITE_OFFICIAL_LOGO_CHANGED: ${name}`);
}
const renderer=await readFile(resolve(root,'apps/desktop/src/SuiteIcon.svelte'),'utf8');
for(const attribute of ['viewBox="0 0 24 24"','fill="none"','stroke="currentColor"','stroke-width="1.5"','stroke-linecap="round"','stroke-linejoin="round"'])if(!renderer.includes(attribute))throw Error('SUITE_ICON_RENDERER_INVALID');
for(const [name,svg]of Object.entries(ICONOS)){
 if(/<(?!\/?(?:path|circle|rect|ellipse|line|polyline|polygon)\b)|\b(?:fill|stroke|style|href|on\w+)=|\p{Extended_Pictographic}/u.test(svg))throw Error(`SUITE_ICON_UNSAFE: ${name}`);
}
const adapter=await readFile(resolve(root,'apps/desktop/src/Icon.svelte'),'utf8');
if(adapter.includes('<svg')||adapter.includes('<path')||!adapter.includes('SuiteIcon'))throw Error('SUITE_ICON_ADAPTER_HAS_GEOMETRY');
if(process.argv[2]==='--master'){
 const master=process.argv[3];if(!master)throw Error('SUITE_ICON_MASTER_REQUIRED');
 for(const [copy,file]of [['iconos.ts','iconos.ts'],['SuiteIcon.svelte','Icon.svelte']])if(!Buffer.from(await readFile(resolve(root,'apps/desktop/src',copy))).equals(await readFile(resolve(master,file))))throw Error('SUITE_ICON_MASTER_DRIFT');
}
console.log(`Iconos suite: ${Object.keys(ICONOS).length} geometrías estáticas, trazo 1.5 y copias verificadas.`);
