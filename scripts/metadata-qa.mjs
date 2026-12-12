// Solo datos privados del entorno aislado: nunca el perfil habitual.
import assert from 'node:assert/strict';
import { mkdir, readFile, writeFile } from 'node:fs/promises';
import { resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { WebKit } from './webkit-client.mjs';

const root = fileURLToPath(new URL('../', import.meta.url));
const base = resolve(root, 'target/qa-session');
assert.equal(process.env.NB_HUB_QA_DIR, resolve(base, 'sound'));
assert.equal(process.env.XDG_DATA_HOME, resolve(base, 'data'));
assert.equal(process.env.XDG_CONFIG_HOME, resolve(base, 'config'));
const output = resolve(root, 'target/qa-metadata');
await mkdir(output, { recursive: true });
const expectedPath = resolve(output, 'expected.json');
const page = await WebKit.connect(9340, 120000);
const invoke = (command, args = {}) => page.evaluate(
  `(async()=>{try{return {ok:true,value:await window.__TAURI_INTERNALS__.invoke(${JSON.stringify(command)},${JSON.stringify(args)})};}catch(error){return {ok:false,code:error};}})()`
);
const status = async () => {
  const response = await invoke('distribution_status');
  assert.equal(response.ok, true, JSON.stringify(response));
  return response.value;
};
try {
  await page.until(`document.querySelectorAll('.app-card').length===2`);
  const initial = await status();
  assert.equal(initial.metadataSupported, true);
  if (process.argv.includes('--restore')) {
    const expected = JSON.parse(await readFile(expectedPath, 'utf8'));
    assert.deepEqual(initial.metadata, expected.metadata);
    assert.equal(initial.offer.artifactId, expected.artifactId);
    await new Promise(r => setTimeout(r, 2500));
    assert.deepEqual((await status()).metadata, expected.metadata);
    console.log('Metadata QA: reinicio conserva catálogo y fecha de consulta; no acepta una consulta automática.');
  } else {
    assert.equal(initial.metadata, null, 'QA_REQUIRES_NEW_METADATA_STORE');
    assert.deepEqual(await invoke('check_sound_updates', { consent: false }), { ok: false, code: 'NO_CONSENT' });
    assert.equal((await status()).metadata, null);
    await page.evaluate(`document.querySelectorAll('nav button')[0].click()`);
    await page.until(`Boolean(document.querySelector('.app-card.sound .card-menu button'))`);
    await page.evaluate(`document.querySelector('.app-card.sound .card-menu button').click()`);
    await page.until(`Boolean(document.querySelector('.context-menu'))`);
    assert.equal(await page.evaluate(`(()=>{const b=[...document.querySelectorAll('.context-menu button')].find(b=>b.textContent.trim()==='Buscar actualizaciones');b?.click();return !!b;})()`), true);
    await page.until(`Boolean(document.querySelector('.toast'))`, 60000);
    const result = await status();
    assert.equal(result.metadata?.fresh, true, JSON.stringify(result));
    assert.equal(result.metadata.version, '2.1.3');
    assert.equal(result.offer.version, '2.1.3');
    assert.equal(result.offer.artifactId, 'sound-linux-x64-tar-v2.1.3');
    await writeFile(expectedPath, JSON.stringify({ metadata: result.metadata, artifactId: result.offer.artifactId }));
    await page.screenshot(resolve(output, 'checked.png'));
    console.log('Metadata QA: rechazo sin consentimiento y consulta explícita desde la ventana con firma editorial real.');
  }
} finally {
  page.close();
}
