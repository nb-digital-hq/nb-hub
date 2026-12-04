// Solo desarrollo: inspector de la ventana de Sound iniciada con datos temporales.
import { pathToFileURL } from 'node:url';
import { resolve } from 'node:path';

const [soundRoot, phase] = process.argv.slice(2);
if (!soundRoot || !['prepare', 'finish', 'disconnected'].includes(phase)) throw new Error('SOUND_UI_USAGE');
const { Inspector, esperar } = await import(pathToFileURL(resolve(soundRoot, 'scripts/qa/inspector.mjs')));
const inspector = await Inspector.conectar();
const selector = `([...document.querySelectorAll('.ajuste')].find(e => e.querySelector('.rotulo')?.textContent.includes('Copias automáticas'))?.querySelector('.gatillo'))`;
async function until(expression) {
  const deadline = Date.now() + 20000;
  while (Date.now() < deadline) {
    try {
      if (await inspector.evaluar(expression)) return;
    } catch {
      // La navegación inicial de WebKit puede reemplazar su contexto de evaluación.
    }
    await esperar(100);
  }
  throw new Error('SOUND_UI_ASSERTION_FAILED');
}
try {
  if (phase === 'prepare') {
    await until(`Boolean(document.querySelector('a[href="/ajustes"]'))`);
    await inspector.evaluar(`document.querySelector('a[href="/ajustes"]').click()`);
    await until(`${selector}?.textContent.includes('Cada día')`);
    // La siguiente conexión comprueba esta misma página sin navegación ni recarga.
    await inspector.evaluar(`window.__nbFrequencyPage = 'ready'`);
    console.log('Sound UI: ajuste abierto en Cada día.');
  } else if (phase === 'finish') {
    await until(`window.__nbFrequencyPage === 'ready' && ${selector}?.textContent.includes('Cada semana')`);
    await inspector.evaluar(`${selector}.dispatchEvent(new KeyboardEvent('keydown', {key:'ArrowDown', bubbles:true}))`);
    await until(`${selector}?.textContent.includes('Cada mes')`);
    console.log('Sound UI: cambio externo visible sin recarga y selección nativa de Cada mes.');
  } else {
    const state = await inspector.evaluar(`window.__TAURI_INTERNALS__.invoke('copia_frecuencia_estado')`);
    if (state.cadaDias !== 30) throw new Error('SOUND_UI_INDEPENDENT_STATE_MISMATCH');
    await inspector.evaluar(`window.__TAURI_INTERNALS__.invoke('salud')`);
    console.log('Sound UI: puente y estado nativos operativos después de cerrar el enlace.');
  }
} finally { inspector.cerrar(); }
