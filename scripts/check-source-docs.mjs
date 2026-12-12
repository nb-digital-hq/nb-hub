/** Comprueba presencia editorial de APIs; Rustdoc/TypeScript verifican su sintaxis por separado. */
import {readFile,readdir} from 'node:fs/promises';
import {resolve,relative} from 'node:path';
const root=process.argv[2]==='--root'?resolve(process.argv[3]):resolve(import.meta.dirname,'..');
const failures=[];let rustItems=0,tsItems=0,components=0;
async function walk(dir){const result=[];for(const entry of await readdir(dir,{withFileTypes:true})){if(['target','node_modules','.git','dist','gen'].includes(entry.name))continue;const p=resolve(dir,entry.name);if(entry.isDirectory())result.push(...await walk(p));else result.push(p);}return result;}
function preceding(text,index){return text.slice(0,index).replace(/(?:\s*#\[(?:[^\[\]]|\[[^\[\]]*\])*\])+\s*$/u,'').trimEnd();}
for(const file of [...await walk(resolve(root,'crates')),...await walk(resolve(root,'apps/desktop/src-tauri/src'))]){
 if(!file.endsWith('.rs'))continue;const text=await readFile(file,'utf8'),name=relative(root,file);
 if(/\p{Extended_Pictographic}|\uFE0F/u.test(text))failures.push(`${name}: pictograma Unicode no permitido`);
 if(/\b(?:TODO|FIXME)\s*:/u.test(text))failures.push(`${name}: marcador sin fecha/contexto`);
 if(!text.trimStart().startsWith('//!'))failures.push(`${name}: falta propósito de módulo`);
 for(const match of text.matchAll(/^\s*pub(?:\([^)]*\))?\s+(?:(?:async|const|unsafe)\s+)?(fn|struct|enum|trait|type|const|mod|static)\s+(\w+)/gmu)){
  rustItems++;const before=preceding(text,match.index);const lines=[];for(const line of before.split('\n').reverse()){if(!line.trim().startsWith('///'))break;lines.unshift(line.trim());}const block=lines.join('\n');
  if(!block)failures.push(`${name}: falta /// en ${match[2]}`);
  if(match[1]==='fn'){
   const signature=text.slice(match.index+match[0].length).split(/[;{]/u,1)[0];
   if(signature.includes('Result')&&!block.includes('# Errors'))failures.push(`${name}: falta # Errors en ${match[2]}`);
  }
 }
 for(const trait of text.matchAll(/^pub trait \w+[^{}]*\{([\s\S]*?)^\}/gmu)){
  const body=trait[1];for(const method of body.matchAll(/^\s*(fn|type) (\w+)/gmu)){
   const before=preceding(body,method.index),lines=[];for(const line of before.split('\n').reverse()){if(!line.trim().startsWith('///'))break;lines.unshift(line.trim());}
   if(!lines.length)failures.push(`${name}: falta documentación del miembro ${method[2]}`);
   const signature=body.slice(method.index+method[0].length).split(/[;{]/u,1)[0];if(method[1]==='fn'&&signature.includes('Result')&&!lines.join('\n').includes('# Errors'))failures.push(`${name}: falta # Errors del miembro ${method[2]}`);
  }
 }
}
for(const file of await walk(resolve(root,'apps/desktop/src'))){
 const name=relative(root,file),text=await readFile(file,'utf8');
 if(file.endsWith('.ts'))for(const match of text.matchAll(/^export (?:async )?(?:function|interface|type|const|class) (\w+)/gmu)){
  tsItems++;if(!/\/\*\*[\s\S]*?\*\/\s*$/u.test(text.slice(0,match.index)))failures.push(`${name}: falta JSDoc en ${match[1]}`);
 }
 if(file.endsWith('.svelte')){components++;if(!/^<!--[\s\S]*?@component[\s\S]*?-->/u.test(text))failures.push(`${name}: falta @component`);}
 if(/\p{Extended_Pictographic}/u.test(text))failures.push(`${name}: pictograma Unicode no permitido`);
 if(/\b(?:TODO|FIXME)\s*:/u.test(text))failures.push(`${name}: marcador sin fecha/contexto`);
}
if(failures.length){for(const f of failures)console.error(f);process.exitCode=1;}else console.log(`Fuente documentada: ${rustItems} ítems Rust, ${tsItems} exportaciones TypeScript, ${components} componentes.`);
