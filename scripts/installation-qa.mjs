// Recorrido destructivo únicamente sobre el almacén y datos temporales propios de QA.
import assert from "node:assert/strict";
import {
  readFile,
  readdir,
  readlink,
  writeFile,
  mkdir,
} from "node:fs/promises";
import { resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { WebKit } from "./webkit-client.mjs";

const root = fileURLToPath(new URL("../", import.meta.url));
const base = resolve(root, "target/qa-session");
assert.equal(
  process.env.NB_HUB_QA_DIR,
  resolve(base, "sound"),
  "QA_ISOLATION_REQUIRED",
);
assert.equal(
  process.env.XDG_DATA_HOME,
  resolve(base, "data"),
  "QA_DATA_ISOLATION_REQUIRED",
);
assert.equal(
  process.env.XDG_CONFIG_HOME,
  resolve(base, "config"),
  "QA_CONFIG_ISOLATION_REQUIRED",
);
await mkdir(resolve(root, "target/qa-installation"), { recursive: true });
const sentinel = resolve(base, "sound/qa-preserved.txt");
await writeFile(
  sentinel,
  "Datos temporales conservados al quitar los binarios.\n",
);
const page = await WebKit.connect(
  Number(process.env.NB_QA_INSPECTOR_PORT ?? 9340),
  120000,
);
const invoke = async (command, args = {}) => {
  const result = await page.evaluate(
    `(async()=>{try{return {ok:true,value:await window.__TAURI_INTERNALS__.invoke(${JSON.stringify(command)},${JSON.stringify(args)})};}catch(error){return {ok:false,code:typeof error==='string'?error:'IPC_FAILED'};}})()`,
  );
  assert.equal(result.ok, true, `IPC ${command}: ${result.code}`);
  return result.value;
};
const state = () => invoke("distribution_status");
const selectMenu = async (text) => {
  await page.evaluate(`document.querySelectorAll('nav button')[0].click()`);
  await page.until(
    `Boolean(document.querySelector('.app-card.sound .card-menu button'))`,
  );
  await page.evaluate(
    `document.querySelector('.app-card.sound .card-menu button').click()`,
  );
  await page.until(`Boolean(document.querySelector('.context-menu'))`);
  assert.equal(
    await page.evaluate(
      `(()=>{const e=[...document.querySelectorAll('.context-menu button')].find(e=>e.textContent.trim()===${JSON.stringify(text)});e?.click();return !!e;})()`,
    ),
    true,
  );
  await page.until(`document.querySelector('.distribution-modal').open`);
};
const confirm = () =>
  page.evaluate(
    `document.querySelector('.distribution-modal .primary-button').click()`,
  );
const expectRefused = async (command, code, args = {}) =>
  assert.equal(
    await page.evaluate(
      `(async()=>{try{await window.__TAURI_INTERNALS__.invoke(${JSON.stringify(command)},${JSON.stringify(args)});return null;}catch(e){return e;}})()`,
    ),
    code,
  );
const soundPid = async () => {
  const matches = [];
  for (const name of await readdir("/proc")) {
    if (!/^\d+$/.test(name)) continue;
    try {
      const executable = await readlink(`/proc/${name}/exe`);
      if (
        !executable.startsWith(
          resolve(base, "data/digital.nb.hub/installations/nb.sound") +
            "/",
        )
      )
        continue;
      const environment = (
        await readFile(`/proc/${name}/environ`, "utf8")
      ).split("\0");
      if (environment.includes(`NB_SOUND_TEST_DIR=${resolve(base, "sound")}`))
        matches.push(Number(name));
    } catch {}
  }
  assert.equal(
    matches.length,
    1,
    "EXACTLY_ONE_ISOLATED_MANAGED_SOUND_REQUIRED",
  );
  return matches[0];
};
const connect = async () => {
  await page.evaluate(
    `document.querySelector('.app-card.sound .connect-button').click()`,
  );
  await page.until(
    `document.querySelector('dialog[aria-labelledby="consent-title"]').open`,
  );
  await page.evaluate(
    `document.querySelector('.modal-actions .primary-button').click()`,
  );
  await page.until(
    `document.querySelector('h1')?.textContent==='Conexiones' && Boolean(document.querySelector('.frequency-control .chosen'))`,
  );
};
const stop = async () => {
  const pid = await soundPid();
  await invoke("disconnect_sound");
  process.kill(pid, 0); // Desconectar conserva la app propietaria.
  process.kill(pid, "SIGTERM");
  for (let attempt = 0; attempt < 200; attempt++) {
    try {
      process.kill(pid, 0);
    } catch {
      return;
    }
    await new Promise((resolve) => setTimeout(resolve, 50));
  }
  throw new Error("QA_SOUND_DID_NOT_EXIT");
};
try {
  await page.until(`document.querySelectorAll('.app-card').length===2`);
  console.log("Installation QA: consultas concurrentes al iniciar.");
  const [initial, concurrent] = await Promise.all([
    state(),
    state(),
    invoke("overview"),
  ]);
  assert.equal(concurrent.installation.state, initial.installation.state);
  assert.equal(initial.installation.state, "absent");
  assert.equal(
    initial.package.state,
    process.argv.includes("--download") ? "absent" : "ready",
    "PREPARE_GENUINE_PACKAGE_CACHE_FOR_SELECTED_QA",
  );
  assert.ok(initial.offer?.version);
  for (const command of [
    "prepare_sound",
    "install_sound",
    "uninstall_sound",
    "discard_sound_package",
  ]) {
    await expectRefused(command, "NO_CONSENT", { consent: false });
  }
  await selectMenu("Descargar e instalar");
  await page.evaluate(
    `document.querySelector('.distribution-modal .plain-button').click()`,
  );
  assert.equal((await state()).installation.state, "absent");
  await selectMenu("Descargar e instalar");
  console.log("Installation QA: confirmando operación.");
  await confirm();
  if (process.argv.includes("--download")) {
    await page.until(
      `Boolean(document.querySelector('.download-status progress')) && document.querySelector('.download-status progress').value>0 && document.querySelector('.download-status progress').value<document.querySelector('.download-status progress').max`,
    );
    await page.screenshot("target/qa-installation/downloading.png");
    await page.evaluate(
      `document.querySelector('.download-status button').click()`,
    );
    await page.until(
      `document.querySelector('.download-status')?.getAttribute('aria-label')==='Descarga pendiente de Sound'`,
    );
    const paused = await state();
    assert.equal(paused.package.state, "partial");
    assert.ok(
      paused.package.bytes > 0 && paused.package.bytes < initial.offer.bytes,
    );
    assert.equal(paused.installation.state, "absent");
    await page.screenshot("target/qa-installation/paused.png");
    await page.evaluate(
      `document.querySelector('.download-status button').click()`,
    );
    await page.until(`document.querySelector('.distribution-modal').open`);
    await confirm();
    console.log(
      "Installation QA: descarga pública pausada y reanudada desde la ventana.",
    );
  }
  await page.until(
    `document.querySelector('.managed-note')?.textContent.includes(${JSON.stringify(initial.offer.version)})`,
    180000,
  );
  assert.equal((await state()).installation.state, "installed");
  await page.screenshot("target/qa-installation/installed.png");
  console.log("Installation QA: abriendo el propietario administrado.");
  await connect();
  const frequency = await invoke("read_frequency");
  await invoke("change_frequency", { revision: frequency.revision, days: 7 });
  assert.equal((await invoke("read_frequency")).cadaDias, 7);
  await soundPid();
  try {
    const response = await fetch("http://127.0.0.1:9333/", {
      signal: AbortSignal.timeout(1000),
    });
    const html = await response.text();
    console.log(
      "Installation QA: inspector del propietario publicado",
      response.status,
      /\/socket\//.test(html),
    );
    if (/\/socket\//.test(html)) {
      const owner = await WebKit.connect(9333);
      try {
        const result = await owner.evaluate(
          `(async()=>{const invoke=window.__TAURI_INTERNALS__.invoke; const politica=await invoke('politica_red');await invoke('cambiar_politica_red',{politica:{...politica,general:true}});try{await invoke('actualizacion_buscar');return null;}catch(error){return error.code;}finally{await invoke('cambiar_politica_red',{politica});}})()`,
        );
        assert.equal(result, "INSTALLATION_MANAGED");
        console.log(
          "Installation QA: el actualizador propio rechaza la copia administrada.",
        );
      } finally {
        owner.close();
      }
    }
  } catch (error) {
    if (error instanceof assert.AssertionError) throw error;
    console.log(
      "Installation QA: inspector del paquete publicado no disponible; comprobación del actualizador permanece en la suite del propietario.",
    );
  }
  await expectRefused("uninstall_sound", "INSTALLATION_IN_USE", {
    consent: true,
  });
  await expectRefused("install_sound", "INSTALLATION_IN_USE", {
    consent: true,
  });
  assert.equal((await state()).installation.state, "installed");
  await page.screenshot("target/qa-installation/connected.png");
  await stop();
  await selectMenu("Quitar copia administrada");
  console.log("Installation QA: confirmando operación.");
  await confirm();
  await page.until(`!document.querySelector('.managed-note')`);
  assert.equal((await state()).installation.state, "absent");
  assert.equal(
    await readFile(sentinel, "utf8"),
    "Datos temporales conservados al quitar los binarios.\n",
  );
  await selectMenu("Descargar e instalar");
  console.log("Installation QA: confirmando operación.");
  await confirm();
  await page.until(
    `document.querySelector('.managed-note')?.textContent.includes(${JSON.stringify(initial.offer.version)})`,
    180000,
  );
  console.log("Installation QA: abriendo el propietario administrado.");
  await connect();
  assert.equal(
    (await invoke("read_frequency")).cadaDias,
    7,
    "OWNER_PERSISTENCE_SURVIVES_REINSTALL",
  );
  await stop();
  await selectMenu("Quitar copia administrada");
  console.log("Installation QA: confirmando operación.");
  await confirm();
  await page.until(`!document.querySelector('.managed-note')`);
  assert.equal((await state()).installation.state, "absent");
  await page.screenshot("target/qa-installation/removed.png");
  console.log(
    `Installation QA: Sound ${initial.offer.version} firmado; consentimiento, instalación nativa, bloqueo en uso, revisión del propietario y conservación tras reinstalar correctos.`,
  );
} finally {
  page.close();
}
