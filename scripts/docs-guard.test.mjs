/** Regresiones del guardián: rechazos reales sobre árboles temporales, sin tocar el repositorio. */
import test from 'node:test';
import assert from 'node:assert/strict';
import {mkdtemp,writeFile,mkdir,rm} from 'node:fs/promises';
import {tmpdir} from 'node:os';
import {join,resolve} from 'node:path';
import {spawnSync} from 'node:child_process';
import {openSync,closeSync,readFileSync} from 'node:fs';
// Los diagnósticos se capturan en el árbol temporal, sin depender de tuberías de stdio.
const run=(script,root)=>{
 const log=join(root,'guard-stderr.log'),fd=openSync(log,'w');
 let result;
 try{result=spawnSync(process.execPath,[resolve(import.meta.dirname,script),'--root',root],{stdio:['ignore','ignore',fd]});}finally{closeSync(fd);}
 if(result.error)throw result.error;
 return {...result,stderr:readFileSync(log,'utf8')};
};
async function fixture(){const root=await mkdtemp(join(tmpdir(),'nb-docs-'));await mkdir(join(root,'docs'));for(const name of ['README.md','README.es.md','AGENTS.md','AUTHORS.md','CHANGELOG.md','CITATION.cff','CODE_OF_CONDUCT.md','CONTRIBUTING.md','LICENSE','NOTICE','PRIVACY.md','SECURITY.md','THIRD-PARTY-NOTICES.md'])await writeFile(join(root,name),`# ${name}\n\nDocumento propio ${name} para el ensayo aislado.\n`);return root;}
test('acepta estados y anclas existentes y rechaza enlaces o truncado',async()=>{const root=await fixture();try{const p=join(root,'docs','guide.md');await writeFile(p,'# Guía\n\n> **Estado:** Aplicable.\n\n[Sección](#sección)\n\n## Sección\n\nContenido revisado.\n');assert.equal(run('check-docs.mjs',root).status,0);await writeFile(p,'# Guía\n\n> **Estado:** Aplicable.\n\n[Error](missing.md)\n\n```rust\n');const r=run('check-docs.mjs',root);assert.equal(r.status,1);assert.match(r.stderr,/enlace inexistente/);assert.match(r.stderr,/truncado/);}finally{await rm(root,{recursive:true,force:true});}});
test('rechaza estado ausente y documentos íntegramente duplicados',async()=>{const root=await fixture();try{const text='# Duplicado\n\nContenido que no declara su estado al comienzo.\n';await writeFile(join(root,'docs','a.md'),text);await writeFile(join(root,'docs','b.md'),text);const r=run('check-docs.mjs',root);assert.equal(r.status,1);assert.match(r.stderr,/estado/);assert.match(r.stderr,/duplicado/);}finally{await rm(root,{recursive:true,force:true});}});
test('exige docs inmediatos y Errors en la API de fuente',async()=>{const root=await mkdtemp(join(tmpdir(),'nb-source-docs-'));try{for(const dir of ['crates/demo/src','apps/desktop/src-tauri/src','apps/desktop/src'])await mkdir(join(root,dir),{recursive:true});const file=join(root,'crates/demo/src/lib.rs');await writeFile(file,'//! Contrato de ensayo.\n/// Operación falible.\npub fn read()->Result<(),()> {Ok(())}\n');assert.match(run('check-source-docs.mjs',root).stderr,/# Errors/);await writeFile(file,'//! Contrato de ensayo.\n/// Operación falible.\n/// # Errors\n/// Rechaza entradas inválidas.\npub fn read()->Result<(),()> {Ok(())}\n');assert.equal(run('check-source-docs.mjs',root).status,0);}finally{await rm(root,{recursive:true,force:true});}});

test('conserva copyright legal y sigue rechazando presentación emoji',async()=>{
 const root=await fixture();try{
  const file=join(root,'legal.md');
  await writeFile(file,'# Aviso legal\n\nCopyright \u00a9 2026. Reservados los derechos de la fuente original.\n');
  assert.equal(run('check-docs.mjs',root).status,0);
  await writeFile(file,'# Aviso legal\n\nCopyright \u00a9\uFE0F 2026. Presentación no admitida.\n');
  assert.equal(run('check-docs.mjs',root).status,1);
  assert.match(run('check-docs.mjs',root).stderr,/pictograma/);
 }finally{await rm(root,{recursive:true,force:true});}
});
