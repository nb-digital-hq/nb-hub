import assert from 'node:assert/strict';
import { WebKit } from './webkit-client.mjs';
const page = await WebKit.connect(Number(process.env.NB_QA_INSPECTOR_PORT ?? 9340));
const screenshot = async (path) => {
  await new Promise((resolve) => setTimeout(resolve, 500));
  await page.screenshot(path);
};
try {
  await page.until(
    `document.querySelectorAll('.app-card').length === 3 && [...document.querySelectorAll('.app-card:not(.selfcare) .installed-label')].every(e=>e.textContent.includes('En este equipo'))`
  );
  assert.equal(
    await page.evaluate(`document.querySelector('h1').textContent==='Aplicaciones'`),
    true
  );
  assert.equal(await page.evaluate(`document.documentElement.scrollWidth <= innerWidth`), true);
  await page.evaluate(`[...document.querySelectorAll('.filters button')].find(e=>e.textContent==='Instaladas').click()`);
  await page.until(`document.querySelectorAll('.app-card').length===2`);
  await page.evaluate(`[...document.querySelectorAll('.filters button')].find(e=>e.textContent==='Todas').click()`);
  await page.evaluate(`document.querySelector('.app-card.sound .card-menu button').click()`);
  await page.until(`Boolean(document.querySelector('.context-menu'))`);
  await page.evaluate(`window.dispatchEvent(new KeyboardEvent('keydown',{key:'Escape'}))`);
  assert.equal(await page.evaluate(`document.querySelector('.context-menu')===null && document.activeElement.id==='menu-nb.sound'`), true);
  await page.evaluate(`document.querySelector('.app-card.sound .card-menu button').click();document.querySelector('main').dispatchEvent(new PointerEvent('pointerdown',{bubbles:true}))`);
  await page.until(`!document.querySelector('.context-menu')`);
  const refused = await page.evaluate(`(async()=>{try{await window.__TAURI_INTERNALS__.invoke('connect_sound',{consent:false});return false;}catch(e){return e==='NO_CONSENT';}})()`);
  assert.equal(refused, true);
  await screenshot('target/qa-hub/applications.png');
  await page.evaluate(`document.querySelector('.preferences-link').click()`);
  await page.until(`!!document.querySelector('.theme-options')`);
  await page.evaluate(
    `document.querySelector('input[name="theme"][value="light"]').click()`
  );
  await page.until(`document.documentElement.dataset.theme === 'light'`);
  await page.evaluate(`document.querySelector('#sidebar-navigation button').click()`);
  await new Promise((r) => setTimeout(r, 250));
  await screenshot('target/qa-hub/light.png');
  await page.evaluate(`document.querySelector('.preferences-link').click()`);
  await page.until(`!!document.querySelector('.theme-options')`);
  await page.evaluate(`document.querySelector('input[name="theme"][value="dark"]').click();document.querySelector('#sidebar-navigation button').click()`);
  await page.evaluate(`document.querySelector('.app-card.sound .connect-button').click()`);
  await page.until(`document.querySelector('dialog[aria-labelledby="consent-title"]').open`);
  await page.evaluate(`document.querySelector('.modal-actions .plain-button').click()`);
  assert.equal(await page.evaluate(`document.querySelectorAll('.frequency-control').length`), 0);
  assert.equal((await page.evaluate(`window.__TAURI_INTERNALS__.invoke('overview')`)).soundConnected, false);
  await page.evaluate(`document.querySelectorAll('nav button')[1].click()`);
  await page.until(`Boolean(document.querySelector('.connection-card'))`);
  await screenshot('target/qa-hub/connections.png');
  await page.evaluate(`document.querySelectorAll('nav button')[0].click()`);
  console.log(
    'Desktop QA: tres tarjetas, dos instalaciones de referencia, navegación, consentimiento cancelado, temas y ausencia de desbordamiento correctos.'
  );
  if (process.argv.includes('--connect')) {
    const connectedAt = performance.now();
    await page.evaluate(
      `document.querySelector('.app-card.sound .connect-button').click();document.querySelector('.modal-actions .primary-button').click()`
    );
    await page.until(`document.querySelector('h1')?.textContent==='Conexiones' && Boolean(document.querySelector('.frequency-control .chosen'))`);
    await page.evaluate(
      `[...document.querySelectorAll('.frequency-control button')].find(e=>e.textContent==='Cada día').click()`
    );
    await page.until(
      `document.querySelector('.frequency-control .chosen')?.textContent==='Cada día'`
    );
    await page.until(`!document.querySelector('.frequency-control button').disabled`);
    await page.evaluate(
      `[...document.querySelectorAll('.frequency-control button')].find(e=>e.textContent==='Cada semana').click()`
    );
    await page.until(
      `document.querySelector('.frequency-control .chosen')?.textContent==='Cada semana'`
    );
    await page.until(`!document.querySelector('.frequency-control button').disabled`);
    const state = await page.evaluate(`window.__TAURI_INTERNALS__.invoke('read_frequency')`);
    assert.equal(state.cadaDias, 7);
    const sound = await WebKit.connect(Number(process.env.NB_QA_SOUND_INSPECTOR_PORT ?? 9333));
    try {
      await sound.until(`Boolean(document.querySelector('a[href="/ajustes"]'))`);
      await sound.evaluate(`document.querySelector('a[href="/ajustes"]').click()`);
      const selector = `([...document.querySelectorAll('.ajuste')].find(e=>e.querySelector('.rotulo')?.textContent.includes('Copias automáticas'))?.querySelector('.gatillo'))`;
      await sound.until(`${selector}?.textContent.includes('Cada semana')`);
      const started = Date.now();
      await sound.evaluate(
        `${selector}.dispatchEvent(new KeyboardEvent('keydown',{key:'ArrowDown',bubbles:true}))`
      );
      await sound.until(`${selector}?.textContent.includes('Cada mes')`);
      await page.until(
        `document.querySelector('.frequency-control .chosen')?.textContent==='Cada mes'`
      );
      console.log(
        `Desktop QA: cambio nativo mensual visible en Hub en ${Date.now() - started} ms (una muestra, incluye ambos DOM).`
      );
    } finally {
      sound.close();
    }
    if (process.argv.includes('--lease')) {
      // Desactivar el sondeo del frontend durante una vigencia completa: la
      // renovación debe depender del supervisor Rust, no de la visibilidad web.
      await page.evaluate(`Object.defineProperty(document,'hidden',{configurable:true,value:true})`);
      while (performance.now() - connectedAt < 16 * 60 * 1000) {
        await new Promise(resolve => setTimeout(resolve, 30000));
        console.log(`Sesión real sin sondeo web: ${Math.floor((performance.now()-connectedAt)/1000)} s.`);
      }
      await page.evaluate(`delete document.hidden;document.dispatchEvent(new Event('visibilitychange'))`);
      assert.equal((await page.evaluate(`window.__TAURI_INTERNALS__.invoke('overview')`)).soundConnected, true);
      assert.equal((await page.evaluate(`window.__TAURI_INTERNALS__.invoke('read_frequency')`)).cadaDias, 30);
      await page.evaluate(`[...document.querySelectorAll('.frequency-control button')].find(e=>e.textContent==='Cada semana').click()`);
      await page.until(`document.querySelector('.frequency-control .chosen')?.textContent==='Cada semana'`);
      await page.until(`!document.querySelector('.frequency-control button').disabled`);
      await page.evaluate(`[...document.querySelectorAll('.frequency-control button')].find(e=>e.textContent==='Cada mes').click()`);
      await page.until(`document.querySelector('.frequency-control .chosen')?.textContent==='Cada mes'`);
      console.log('Sesión real superior a 15 minutos: lectura y escritura confirmadas tras renovar sin sondeo del frontend.');
    }
    await screenshot('target/qa-hub/connected.png');
    await page.evaluate(`document.querySelectorAll('nav button')[1].click()`);
    await page.until(`Boolean(document.querySelector('.connection-row button'))`);
    await page.evaluate(`document.querySelector('.connection-row button').click()`);
    await page.until(
      `document.querySelector('.connection-row button')?.textContent.includes('Conectar')`
    );
    await page.evaluate(`document.querySelectorAll('nav button')[0].click()`);
    assert.equal((await page.evaluate(`window.__TAURI_INTERNALS__.invoke('overview')`)).soundConnected, false);
    const denied = await page.evaluate(`(async()=>{try{await window.__TAURI_INTERNALS__.invoke('read_frequency');return false;}catch(e){return e==='UNAVAILABLE';}})()`);
    assert.equal(denied, true);
    const independent = await WebKit.connect(Number(process.env.NB_QA_SOUND_INSPECTOR_PORT ?? 9333));
    try {
      const native = await independent.evaluate(`window.__TAURI_INTERNALS__.invoke('copia_frecuencia_estado')`);
      assert.equal(native.cadaDias, 30);
      await independent.evaluate(`window.__TAURI_INTERNALS__.invoke('salud')`);
    } finally { independent.close(); }

    await page.evaluate(`document.querySelector('.app-card.sound .open-button').click()`);
    await page.until(`document.querySelector('.toast')?.textContent.includes('ya está abierto')`);
    await page.evaluate(`document.querySelector('.app-card.books .open-button').click()`);
    await page.until(`document.querySelector('.toast')?.textContent.includes('NB Books se está abriendo')`);
    console.log('Desktop QA: enlace real, cambios bidireccionales, revocación y apertura de aplicaciones correctos.');
  }
} finally {
  page.close();
}
