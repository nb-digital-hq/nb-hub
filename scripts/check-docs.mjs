/** Integridad documental: presencia, estados, referencias y límites editoriales revisables. */
import {readdir,readFile,stat} from 'node:fs/promises';
import {createHash} from 'node:crypto';
import {dirname,extname,resolve,relative} from 'node:path';
const root=process.argv[2]==='--root'?resolve(process.argv[3]):resolve(import.meta.dirname,'..'),excluded=new Set(['target','node_modules','.git','dist','gen']);
const errors=[],seen=new Map();
async function collect(dir){const result=[];for(const e of await readdir(dir,{withFileTypes:true})){if(excluded.has(e.name))continue;const p=resolve(dir,e.name);if(e.isDirectory())result.push(...await collect(p));else if(e.isFile()&&extname(p)==='.md')result.push(p);}return result;}
function headings(text){const ids=new Set(),counts=new Map();for(const m of text.matchAll(/^#{1,6}\s+(.+)$/gmu)){const slug=m[1].toLowerCase().replace(/<[^>]*>/gu,'').replace(/[^\p{L}\p{N}_\-\s]/gu,'').trim().replace(/\s/gu,'-');const n=counts.get(slug)??0;counts.set(slug,n+1);ids.add(n?`${slug}-${n}`:slug);}for(const m of text.matchAll(/\bid=["']([^"']+)["']/gu))ids.add(m[1]);return ids;}
const files=await collect(root);
for(const file of files){const text=await readFile(file,'utf8'),name=relative(root,file).replaceAll('\\','/');if(text.trim().length<25)errors.push(`${name}: vacío o insuficiente`);if(!/^# .+/u.test(text))errors.push(`${name}: falta título inicial`);if(!text.endsWith('\n'))errors.push(`${name}: falta salto final`);
 if(name.startsWith('docs/')&&!/^> \*\*Estado:\*\* (?:Implementado|Aceptado|Aplicable)\b/mu.test(text.split('\n').slice(0,10).join('\n')))errors.push(`${name}: falta estado válido al inicio`);
 if(/\p{Extended_Pictographic}|\uFE0F/u.test(text.replace(/[©®]/gu,'')))errors.push(`${name}: pictograma Unicode`);
 const hash=createHash('sha256').update(text.replace(/\r\n/gu,'\n').trim()).digest('hex');if(seen.has(hash))errors.push(`${name}: duplicado íntegro de ${seen.get(hash)}`);else seen.set(hash,name);
 let fence=null;for(const [index,line]of text.split('\n').entries()){
  if(line.trimEnd()!==line)errors.push(`${name}:${index+1}: espacios finales`);
  const f=line.match(/^\s{0,3}(`{3,}|~{3,})/u);if(f){if(!fence)fence=f[1];else if(f[1][0]===fence[0]&&f[1].length>=fence.length)fence=null;}
  if(!fence&&/^\|.*\|\s*#{1,6}\s/u.test(line))errors.push(`${name}:${index+1}: encabezado absorbido por tabla`);
 }
 if(fence)errors.push(`${name}: bloque de código truncado`);
 for(const match of text.matchAll(/\]\((<[^>]+>|[^)\s]+)\)/gu)){
  const target=match[1].replace(/^<|>$/gu,'');if(/^[a-z][a-z\d+.-]*:/iu.test(target))continue;const [path,anchor]=target.split('#');const destination=path?resolve(dirname(file),decodeURIComponent(path)):file;
  try{await stat(destination);if(anchor&&destination.endsWith('.md')&&!headings(await readFile(destination,'utf8')).has(decodeURIComponent(anchor)))errors.push(`${name}: ancla inexistente ${target}`);}catch{errors.push(`${name}: enlace inexistente ${target}`);}
 }
}
for(const file of ['README.md','README.es.md','AGENTS.md','AUTHORS.md','CHANGELOG.md','CITATION.cff','CODE_OF_CONDUCT.md','CONTRIBUTING.md','LICENSE','NOTICE','PRIVACY.md','SECURITY.md','THIRD-PARTY-NOTICES.md']){try{if((await readFile(resolve(root,file),'utf8')).trim().length<25)errors.push(`${file}: archivo comunitario vacío`);}catch{errors.push(`${file}: archivo comunitario ausente`);}}
if(errors.length){errors.forEach(e=>console.error(e));process.exitCode=1;}else console.log(`Documentación: ${files.length} archivos; estados, enlaces/anclas, unicidad y estructura correctos.`);
