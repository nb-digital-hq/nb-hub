// Recorrido de presentación sobre una ventana nativa y un perfil QA aislado.
import assert from 'node:assert/strict';
import {mkdir,readFile,writeFile} from 'node:fs/promises';
import {WebKit} from './webkit-client.mjs';
const page=await WebKit.connect(Number(process.env.NB_QA_INSPECTOR_PORT ?? 9342),30000);
const output=process.env.NB_QA_VISUAL_OUTPUT ?? 'target/f24-visual-qa';
await mkdir(output,{recursive:true});
const errors=[];
const receive=page.receive.bind(page);
page.receive=packet=>{
 if(packet.method==='Console.messageAdded' && packet.params.message.level==='error') errors.push(packet.params.message.text);
 receive(packet);
};
const wait=ms=>new Promise(resolve=>setTimeout(resolve,ms));
const screenshot=async name=>{await wait(250);const scale=await page.evaluate(`(JSON.parse(localStorage.getItem('nb.hub.interface.v1'))?.scale ?? 100)/100`);await page.screenshot(`${output}/${name}.png`,scale);};
const noOverflow=()=>page.evaluate(`document.documentElement.scrollWidth<=innerWidth+1 && document.querySelector('main').scrollWidth<=document.querySelector('main').clientWidth+1 && Array.from(document.querySelectorAll('main > *')).every(el=>el.getBoundingClientRect().right<=innerWidth+1)`);
const goApps=async()=>{await page.evaluate(`document.querySelector('#sidebar-navigation button').click()`);await page.until(`document.querySelectorAll('.app-card').length===3`);};
const settings=async()=>{await page.evaluate(`document.querySelector('.preferences-link').click()`);await page.until(`!!document.querySelector('.theme-options')`);};
const selector = label => `button[role="combobox"][aria-label=${JSON.stringify(label)}]`;
const openSelector = async label => {
 await page.evaluate(`document.querySelector(${JSON.stringify(selector(label))}).scrollIntoView({block:'nearest'})`);
 await wait(100);
 await page.evaluate(`document.querySelector(${JSON.stringify(selector(label))}).click()`);
 await page.until(`!!document.querySelector('.select-popup') && getComputedStyle(document.querySelector('.select-popup')).visibility!=='hidden'`);
 const rect=await page.evaluate(`(()=>{const r=document.querySelector('.select-popup').getBoundingClientRect();return {left:r.left,top:r.top,right:r.right,bottom:r.bottom,width:innerWidth,height:innerHeight};})()`);
 assert.equal(await page.evaluate(`document.querySelector('.select-popup').scrollWidth<=document.querySelector('.select-popup').clientWidth+1`),true,'El menú no debe desplazarse horizontalmente');
 assert.ok(rect.left>=7 && rect.top>=7 && rect.right<=rect.width-7+1 && rect.bottom<=rect.height-7+1,JSON.stringify(rect));
};
const choose=async(label,value)=>{
 await openSelector(label);
 await page.evaluate(`document.querySelector('.select-popup [data-value=${JSON.stringify(String(value))}]').click()`);
 await page.until(`!document.querySelector('.select-popup')`);
};

try {
 await page.send('Console.enable');
 await page.until(`!!document.querySelector('main')`);
 if(process.argv.includes('--restore')) {
  await page.until(`!!document.querySelector('.theme-options')`);
  const saved=await page.evaluate(`JSON.parse(localStorage.getItem('nb.hub.interface.v1'))`);
  assert.equal(saved.layout,'list');assert.equal(saved.sidebarCollapsed,true);assert.equal(saved.scale,125);assert.equal(saved.font,'plex');assert.equal(saved.lastView,'settings');
  await page.until(`document.documentElement.dataset.font==='plex' && document.querySelector('.workspace').classList.contains('sidebar-collapsed')`);
  assert.equal(await page.evaluate(`document.querySelector('button[role="combobox"][aria-label="Escala de la interfaz"]').textContent.trim().split(' ')[0]`),'125');
  await screenshot('restored-settings');
  await choose('Escala de la interfaz',100);await choose('Tipografía','inter');
  await page.evaluate(`document.querySelector('.sidebar-toggle').click()`);
  await goApps();await page.evaluate(`document.querySelector('[aria-label="Cuadrícula mediana"]').click()`);
  await page.until(`document.querySelector('.app-grid').dataset.layout==='medium'`);
  assert.equal(await noOverflow(),true);
  await screenshot('final-applications');
  console.log('Persistencia comprobada tras cerrar y volver a iniciar el proceso nativo.');
 } else {
  await goApps();
  assert.equal(await page.evaluate(`document.querySelector('.brand').textContent.trim()`),'');
  assert.equal(await page.evaluate(`document.querySelector('.sidebar-version')`),null);
  assert.equal(await page.evaluate(`!!document.querySelector('.topbar .host-status')`),true);
  assert.equal(await page.evaluate(`Array.from(document.images).every(img=>img.currentSrc.endsWith('.svg') && img.complete && img.naturalWidth>0)`),true);
  const layouts={};
  for(const [layout,label] of [['small','Cuadrícula pequeña'],['medium','Cuadrícula mediana'],['large','Cuadrícula grande'],['list','Lista']]) {
   await page.evaluate(`document.querySelector('[aria-label=${JSON.stringify(label)}]').click()`);
   await page.until(`document.querySelector('.app-grid').dataset.layout===${JSON.stringify(layout)}`);
   assert.equal(await noOverflow(),true,layout);
   layouts[layout]=await page.evaluate(`({width:document.querySelector('.app-card').getBoundingClientRect().width,icon:document.querySelector('.app-icon').getBoundingClientRect().width})`);
   await page.evaluate(`document.querySelector('.app-card.sound .card-menu button').click()`);
   await page.until(`!!document.querySelector('.context-menu')`);
   await page.evaluate(`window.dispatchEvent(new KeyboardEvent('keydown',{key:'Escape'}))`);
   await page.until(`!document.querySelector('.context-menu')`);
   assert.equal(await page.evaluate(`document.activeElement.id`),'menu-nb.sound');
   await screenshot(`applications-${layout}`);
  }
  assert.ok(layouts.small.icon<layouts.medium.icon && layouts.medium.icon<layouts.large.icon);
  assert.ok(layouts.small.width<layouts.medium.width && layouts.medium.width<=layouts.large.width);
  await page.evaluate(`document.querySelector('.sidebar-toggle').click()`);
  await page.until(`document.querySelector('.workspace').classList.contains('sidebar-collapsed')`);
  assert.equal(await page.evaluate(`document.querySelector('.sidebar-toggle').getAttribute('aria-expanded')`),'false');
  await screenshot('sidebar-collapsed');
  await page.evaluate(`document.querySelectorAll('#sidebar-navigation button')[1].click()`);
  await page.until(`document.querySelectorAll('.mini-app img').length===2`);
  assert.equal(await page.evaluate(`Array.from(document.querySelectorAll('.mini-app img')).every(img=>img.complete && img.naturalWidth===1024 && img.currentSrc.endsWith('.svg'))`),true);
  assert.equal(await noOverflow(),true);
  await screenshot('connections');
  await settings();
  assert.equal(await page.evaluate(`document.querySelector('dialog.preferences-modal')`),null);
  assert.equal(await page.evaluate(`document.querySelectorAll('select').length`),0);
  assert.equal(await page.evaluate(`document.querySelector('.type-specimen')`),null);
  assert.equal(await page.evaluate(`document.body.textContent.includes('Árbol, conexión, pingüino')`),false);
  assert.equal(await page.evaluate(`document.querySelectorAll('input[name="accent"]').length`),11);
  for(const seed of ['#d9a441','#c8674a','#7fa88b','#8a9ac9','#b07fb0','#6f9ec9']) {
   await page.evaluate(`document.querySelector('input[name="accent"][value=${JSON.stringify(seed)}]').click()`);
   await page.until(`document.documentElement.dataset.seed===${JSON.stringify(seed)}`);
  }
  await page.evaluate(`document.querySelector('input[name="accent"][value="#8266c7"]').click()`);
  await openSelector('Tipografía');
  const key=async name=>page.evaluate(`document.querySelector('button[role="combobox"][aria-label="Tipografía"]').dispatchEvent(new KeyboardEvent('keydown',{key:${JSON.stringify(name)},bubbles:true,cancelable:true}))`);
  await key('End');
  assert.equal(await page.evaluate(`document.documentElement.dataset.font`),'inter');
  await key('Escape');
  await page.until(`!document.querySelector('.select-popup')`);
  assert.equal(await page.evaluate(`document.activeElement.getAttribute('aria-label')`),'Tipografía');
  await openSelector('Tipografía');
  await key('Home');await key('ArrowDown');await key('Enter');
  await page.until(`document.documentElement.dataset.font==='plex'`);
  await openSelector('Tipografía');
  await screenshot('font-menu');
  await page.evaluate(`document.querySelector('.section-heading h2').dispatchEvent(new PointerEvent('pointerdown',{bubbles:true}))`);
  await page.until(`!document.querySelector('.select-popup')`);
  await page.evaluate(`[...document.querySelectorAll('.settings-navigation button')].find(button=>button.textContent.trim()==='Aplicaciones').click()`);
  await choose('Vista predeterminada de aplicaciones','list');
  await page.evaluate(`[...document.querySelectorAll('.settings-navigation button')].find(button=>button.textContent.trim()==='Apariencia').click()`);
  const originalWidth=await page.evaluate('innerWidth');
  const inter=await page.evaluate(`document.fonts.load('14px \"Inter Variable\"').then(faces=>faces.map(face=>face.status))`);
  assert.ok(inter.length>0 && inter.every(status=>status==='loaded'));
  await choose('Escala de la interfaz',150);
  await page.until(`innerWidth < ${originalWidth} * .8`);
  assert.equal(await noOverflow(),true,'escala150');
  await screenshot('settings-scale-150');
  await choose('Escala de la interfaz',80);
  await page.until(`innerWidth > ${originalWidth} * 1.1`);
  assert.equal(await noOverflow(),true,'escala80');
  await choose('Escala de la interfaz',100);
  await page.until(`Math.abs(innerWidth-${originalWidth})<3`);
  const invalid=await page.evaluate(`(async()=>{try{await window.__TAURI_INTERNALS__.invoke('set_interface_scale',{percent:999});return null;}catch(error){return error;}})()`);
  assert.equal(invalid,'INTERFACE_SCALE_INVALID');
  await choose('Tipografía','plex');
  await page.until(`document.documentElement.dataset.font==='plex'`);
  const font=await page.evaluate(`document.fonts.load('14px "IBM Plex Sans Variable"').then(faces=>faces.map(face=>({family:face.family,status:face.status})))`);
  assert.ok(font.length>0 && font.every(face=>face.status==='loaded'));
  for(const theme of ['light','dark']) {
   await page.evaluate(`document.querySelector('input[name="theme"][value=${JSON.stringify(theme)}]').click()`);
   await page.until(`document.documentElement.dataset.theme===${JSON.stringify(theme)}`);
   assert.equal(await noOverflow(),true,theme);
   await screenshot(`settings-${theme}`);
  }
  await page.evaluate(`document.querySelector('input[name="accent"][value="#648d6b"]').click();document.querySelector('input[name="accent"][value="#a14f79"]').click()`);
  await page.until(`document.documentElement.dataset.seed==='#a14f79'`);
  await page.evaluate(`document.querySelector('input[aria-label="Contraste alto"]').click()`);
  await page.until(`document.documentElement.dataset.contrast==='high'`);
  await screenshot('settings-high-contrast');
  await page.evaluate(`document.querySelector('input[aria-label="Contraste alto"]').click();document.querySelector('input[name="accent"][value="#8266c7"]').click()`);
  await page.evaluate(`[...document.querySelectorAll('.settings-navigation button')].find(button=>button.textContent.trim()==='Actualizaciones').click()`);
  await page.until(`!!document.querySelector('.update-summary')`);
  const status=await page.evaluate(`window.__TAURI_INTERNALS__.invoke('hub_update_status')`);
  assert.equal(status.currentVersion,'1.0.0');assert.equal(status.supported,false);
  for(const command of ['check_hub_update','prepare_hub_update','install_hub_update']) {
    assert.equal(await page.evaluate(`(async()=>{try{await window.__TAURI_INTERNALS__.invoke(${JSON.stringify(command)},{consent:false});return null;}catch(error){return error;}})()`),'NO_CONSENT');
  }
  await page.evaluate(`[...document.querySelectorAll('.update-actions button')].find(button=>button.textContent.trim()==='Comprobar actualizaciones').click()`);
  await page.until(`!!document.querySelector('.settings-content [role="alert"]')`,45000);
  assert.equal(await page.evaluate(`document.querySelector('.settings-content [role="alert"]').textContent.includes('No se pudo consultar el canal')`),true);
  assert.equal(await page.evaluate(`!!document.querySelector('.update-result')`),false);
  await screenshot('updates-channel-unavailable');
  await page.evaluate(`[...document.querySelectorAll('.settings-navigation button')].find(button=>button.textContent.trim()==='Apariencia').click()`);
  await choose('Escala de la interfaz',125);
  await page.until(`JSON.parse(localStorage.getItem('nb.hub.interface.v1')).scale===125 && Math.abs(innerWidth-${originalWidth/1.25})<4`);
  // Esperar a que WebKit vacíe el almacenamiento antes de terminar el proceso QA por señal.
  await wait(1500);
  assert.equal(await noOverflow(),true);
  assert.deepEqual(errors,[]);
  await writeFile(`${output}/proof.json`,JSON.stringify({baselineWidth:originalWidth,layouts,font,scale:[80,100,125,150],nativeScaleRejectsInvalid:true,desktopSelectors:true,booksAccents:6,channelUnavailable:true,errors},null,2)+'\n');
  console.log('Cuatro vistas, riel persistente, ajustes como página, temas/contraste, dos fuentes locales, zoom nativo y canal inaccesible comprobados.');
 }
 assert.deepEqual(errors,[]);
} catch(error) {
 console.log(await page.evaluate(`({width:innerWidth,root:document.documentElement.scrollWidth,main:{client:document.querySelector('main').clientWidth,scroll:document.querySelector('main').scrollWidth},wide:Array.from(document.querySelectorAll('main *')).filter(el=>el.getBoundingClientRect().right>innerWidth).map(el=>({tag:el.tagName,cls:el.className,width:el.getBoundingClientRect().width,right:el.getBoundingClientRect().right})).slice(0,25)})`));
 await screenshot('failed');
 throw error;
} finally {page.close();}
