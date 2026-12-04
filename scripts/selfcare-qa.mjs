// Recorrido de una copia SelfCare administrada, con almacenes y datos temporales propios.
import assert from 'node:assert/strict';
import {execFileSync} from 'node:child_process';
import {readFileSync,readdirSync,readlinkSync,existsSync,mkdirSync} from 'node:fs';
import {join} from 'node:path';
import {fileURLToPath} from 'node:url';
import {WebKit} from './webkit-client.mjs';
const base=process.env.NB_HUB_QA_DIR;
assert.ok(base?.startsWith('/tmp/nb-selfcare-qa-hub-ui-'));
const puerto=Number(process.env.NB_QA_INSPECTOR_PORT??9347);
const pid=execFileSync('ss',['-ltnp',`( sport = :${puerto} )`],{encoding:'utf8'}).match(/pid=(\d+)/)?.[1];assert.ok(pid);
const entorno=readFileSync(`/proc/${pid}/environ`,'utf8').split('\0');
assert.ok(entorno.includes(`NB_HUB_QA_DIR=${base}`));
assert.ok(entorno.includes(`NB_SELFCARE_TEST_DIR=${base}/selfcare`));
const page=await WebKit.connect(puerto,30000);
try{
 await page.until(`document.querySelectorAll('.app-card').length===3`);
 await page.until(`document.querySelector('.app-card.selfcare .managed-note')?.textContent.includes('1.0.0')`);
 assert.equal(await page.evaluate(`document.querySelector('.app-card.selfcare .installed-label')?.textContent.includes('En este equipo')`),true);
 assert.equal(await page.evaluate(`document.documentElement.scrollWidth<=innerWidth`),true);
 await page.evaluate(`document.querySelector('.app-card.selfcare .open-button').click()`);
 await page.until(`document.body.textContent.includes('NB SelfCare se está abriendo.')||document.body.textContent.includes('NB SelfCare ya está abierto.')`);
 const raiz=join(base,'data/digital.nb.hub/installations/nb.selfcare');
 const propios=readdirSync('/proc').filter(n=>/^\d+$/.test(n)).filter(n=>{try{return readlinkSync(`/proc/${n}/exe`).startsWith(raiz+'/');}catch{return false;}});
 assert.equal(propios.length,1);
 assert.ok(readFileSync(`/proc/${propios[0]}/environ`,'utf8').split('\0').includes(`NB_SELFCARE_TEST_DIR=${base}/selfcare`));
 assert.ok(existsSync(join(base,'selfcare/datos/nb-selfcare.sqlite')));
 const salida=fileURLToPath(new URL('../target/qa-selfcare/',import.meta.url));
 mkdirSync(salida,{recursive:true});
 await page.screenshot(join(salida,'integracion.png'));
 console.log('Correcto: tres tarjetas, SelfCare administrado, apertura por su botón y proceso con datos aislados');
 if(process.argv.includes('--uninstall')){
  process.kill(Number(propios[0]),'SIGTERM');
  for(let n=0;n<100&&existsSync(`/proc/${propios[0]}/exe`);n++)await new Promise(r=>setTimeout(r,100));
  assert.equal(existsSync(`/proc/${propios[0]}/exe`),false);
  await page.evaluate(`document.querySelector('.app-card.selfcare .card-menu button').click()`);
  await page.until(`!!document.querySelector('.app-card.selfcare .context-menu')`);
  await page.evaluate(`[...document.querySelectorAll('.app-card.selfcare .context-menu button')].find(e=>e.textContent.includes('Quitar copia administrada')).click()`);
  await page.until(`document.querySelector('.distribution-modal')?.open`);
  await page.screenshot(join(salida,'retirada.png'));
  await page.evaluate(`document.querySelector('.distribution-modal .primary-button').click()`);
  await page.until(`!document.querySelector('.app-card.selfcare .managed-note')&&!document.querySelector('.distribution-modal')?.open`);
  assert.ok(existsSync(join(base,'selfcare/datos/nb-selfcare.sqlite')));
  console.log('Correcto: retirada confirmada desde Hub, con conservación de SQLite');
 }

}finally{page.close();}
