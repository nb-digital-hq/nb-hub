<!--
 @component
 Recursos compartidos reales: modelos, llave y puertos remotos desconectados; elimina frases del DOM al cerrar.
 @props locale selecciona idioma; onnotice entrega avisos al toast común.
-->
<script lang="ts">
  import { recordado, recordar } from './memoria';
  import { onMount } from 'svelte';
  import { invoke } from '@tauri-apps/api/core';
  import Icon from './Icon.svelte';
  import CopyValue from './CopyValue.svelte';
  import MenuSelect from './MenuSelect.svelte';
  import { localize } from './messages';
  import type { Locale } from './i18n';
  import {
    infra,
    pick,
    readCatalog,
    type InfraCommand,
    type InfraState,
    type Estimate
  } from './infrastructure';
  import {
    formatBytes,
    modelPercent,
    tokenFormat,
    infrastructureError
  } from './infrastructure-status';
  let {
    locale,
    onnotice
  }: { locale: Locale; onnotice: (text: string, variant: 'info' | 'success' | 'error') => void } =
    $props();
  const l = (s: string) => localize(locale, s);
  const uid = $props.id();
  let development = $state(false);
  let tab = $state<string>(
      recordado('infra.pestana', ['models', 'backup', 'ports'] as const, 'models')
    ),
    snapshot = $state<InfraState | null>(null),
    busy = $state(false),
    error = $state('');
  let catalogPath = $state(''),
    catalog = $state<{ body: string; signature: string; publisher: string } | null>(null),
    trusted = $state(false),
    localHttp = $state(false);
  let words = $state(24),
    phrase = $state(''),
    confirmPhrase = $state(''),
    importPhrase = $state(''),
    persistKey = $state(false),
    keyMode = $state('generate');
  let source = $state(''),
    destination = $state(''),
    backupPath = $state(''),
    restorePath = $state(''),
    lastBackup = $state<{ app: string; bytes: number; sha256: string; kind: string } | null>(null);
  let token = $state(''),
    persistToken = $state(false),
    service = $state<'cloud' | 'turbo'>('cloud'),
    app = $state('nb.hub'),
    bytes = $state(1_000_000),
    estimate = $state<Estimate | null>(null),
    estimatedInput = $state<{
      app: string;
      service: 'cloud' | 'turbo';
      bytes: number;
      local_free_bytes: number;
    } | null>(null),
    estimateConsent = $state(false);
  let forgetDialog: HTMLDialogElement;
  let forgetKind = $state<'backup' | 'token'>('backup'),
    forgetConfirmed = $state(false);
  let keyDialog: HTMLDialogElement, trustDialog: HTMLDialogElement, removeDialog: HTMLDialogElement;
  let removeId = $state('');
  let alive = true;
  let polling = false;
  const backupRunning = $derived(snapshot?.backup.job?.state === 'running');
  const appName = (id: string) =>
    (
      ({
        'nb.hub': 'NB Hub',
        'nb.sound': 'NB Sound',
        'nb.books': 'NB Books',
        'nb.selfcare': 'NB SelfCare',
        'nb.capital': 'NB Capital',
        'nb.vault': 'NB Vault',
        'nb.memory': 'NB Memory'
      }) as Record<string, string>
    )[id] ?? id;
  const appOptions = [
    'nb.hub',
    'nb.books',
    'nb.sound',
    'nb.selfcare',
    'nb.capital',
    'nb.vault',
    'nb.memory'
  ].map((value) => ({
    value,
    disabled: ['nb.capital', 'nb.vault', 'nb.memory'].includes(value),
    // Nombres oficiales escritos tal cual: derivarlos del identificador daba «NB Selfcare».
    label: `${appName(value)}${['nb.capital', 'nb.vault', 'nb.memory'].includes(value) ? ' · ' + l('Próxima') : ''}`
  }));
  async function refresh() {
    if (polling) return;
    polling = true;
    try {
      const r = await infra({ op: 'status' });
      if (alive && r.type === 'state') {
        snapshot = r;
        if (!busy && r.backup.job?.state === 'completed' && r.backup.job.manifest)
          lastBackup = r.backup.job.manifest;
      }
    } catch (e) {
      if (alive) error = l(infrastructureError(e));
    } finally {
      polling = false;
    }
  }
  async function run(command: InfraCommand, success?: string) {
    if (busy) return null;
    busy = true;
    error = '';
    if (['backup_create', 'backup_verify', 'backup_restore'].includes(command.op))
      lastBackup = null;
    try {
      let r = await infra(command);
      if (r.type === 'backup_started') {
        const id = r.id;
        while (alive) {
          await new Promise((resolve) => setTimeout(resolve, 200));
          const current = await infra({ op: 'status' });
          if (current.type !== 'state') throw 'INFRA_PROTOCOL_ERROR';
          snapshot = current;
          const job = current.backup.job;
          if (!job || job.id !== id) throw 'BACKUP_JOB_UNAVAILABLE';
          if (job.state === 'failed') throw job.error;
          if (job.state === 'completed' && job.manifest) {
            r = { type: 'backup', manifest: job.manifest };
            break;
          }
        }
        if (r.type === 'backup_started') return null;
      }
      if (r.type === 'backup') lastBackup = r.manifest;
      if (success) onnotice(l(success), 'success');
      await refresh();
      return r;
    } catch (e) {
      error = l(infrastructureError(e));
      onnotice(error, 'error');
      return null;
    } finally {
      busy = false;
    }
  }
  async function choose(kind: string, set: (p: string) => void) {
    try {
      const p = await pick(kind);
      if (p) set(p);
    } catch (e) {
      onnotice(l(infrastructureError(e)), 'error');
    }
  }
  async function openCatalog() {
    try {
      catalog = await readCatalog(catalogPath);
      trusted = false;
      trustDialog.showModal();
    } catch (e) {
      error = l(infrastructureError(e));
      onnotice(error, 'error');
    }
  }
  async function acceptCatalog() {
    if (!catalog || !trusted) return;
    const r = await run(
      { op: 'models_import', ...catalog, consent: trusted },
      'Catálogo firmado incorporado.'
    );
    if (r) {
      trustDialog.close();
      catalog = null;
    }
  }
  async function generate() {
    const r = await run({ op: 'backup_generate', words });
    if (r?.type === 'seed') {
      phrase = r.phrase;
      confirmPhrase = '';
      keyMode = 'confirm';
    }
  }
  async function confirmKey() {
    const r = await run(
      { op: 'backup_confirm', phrase: confirmPhrase, store: persistKey },
      'Llave Soberana confirmada.'
    );
    confirmPhrase = '';
    if (r) {
      phrase = '';
      importPhrase = '';
      keyDialog.close();
    }
  }
  async function importKey() {
    const r = await run({ op: 'backup_import', phrase: importPhrase });
    if (r) {
      phrase = '';
      importPhrase = '';
      confirmPhrase = '';
      keyMode = 'confirm';
    }
  }
  async function reveal() {
    const r = await run({ op: 'backup_reveal' });
    if (r?.type === 'seed') {
      phrase = r.phrase;
      keyMode = 'reveal';
      keyDialog.showModal();
    }
  }
  function clearSecrets() {
    phrase = '';
    confirmPhrase = '';
    importPhrase = '';
    if (snapshot?.backup.pendingConfirmation) void run({ op: 'backup_lock' });
  }
  async function calculate() {
    const input = {
      app,
      service,
      bytes: Number(bytes),
      local_free_bytes: snapshot?.models.freeBytes ?? 0
    };
    const r = await run({ op: 'estimate', input });
    if (r?.type === 'estimate') {
      estimate = r.estimate;
      estimatedInput = input;
      estimateConsent = false;
    }
  }
  onMount(() => {
    alive = true;
    void invoke<boolean>('infrastructure_development')
      .then((v) => (development = v))
      .catch(() => {});
    void refresh();
    const timer = setInterval(() => {
      if (!busy && !keyDialog?.open && !trustDialog?.open) void refresh();
    }, 2000);
    return () => {
      alive = false;
      clearInterval(timer);
      phrase = '';
      confirmPhrase = '';
      importPhrase = '';
      token = '';
    };
  });
</script>

<div class="infra-view">
  <div class="infra-tabs segmented" aria-label={l('Recursos compartidos')}>
    {#each [{ id: 'models', label: 'Modelos IA' }, { id: 'backup', label: 'Respaldos' }, { id: 'ports', label: 'NB Cloud / NB Turbo' }] as item}
      <button
        class:chosen={tab === item.id}
        aria-pressed={tab === item.id}
        onclick={() => {
          tab = item.id;
          recordar('infra.pestana', item.id);
          error = '';
        }}>{l(item.label)}</button
      >
    {/each}
  </div>
  {#if tab === 'models'}
    <section class="infra-card" data-panel="models">
      <div class="connection-title">
        <Icon name="folder" size={26} />
        <div>
          <h2>{l('Modelos IA compartidos')}</h2>
          <p>{l('Una copia verificada por equipo, disponible para aplicaciones autorizadas.')}</p>
        </div>
      </div>
      {#if snapshot}<div class="infra-metrics">
          <div>
            <small>{l('Espacio compartido utilizado')}</small><strong
              >{formatBytes(snapshot.models.usedBytes, locale)}</strong
            >
          </div>
          <div>
            <small>{l('Espacio libre en el volumen')}</small><strong
              >{formatBytes(snapshot.models.freeBytes, locale)}</strong
            >
          </div>
          <div>
            <small>{l('Catálogo local')}</small><strong
              >{snapshot.models.catalogRevision
                ? `${l('Revisión')} ${snapshot.models.catalogRevision}`
                : l('Sin catálogo firmado')}</strong
            >
          </div>
        </div>{:else}<p role="status">{l('Consultando el servicio…')}</p>{/if}
      {#each snapshot?.models.models ?? [] as model (model.id)}
        <article class="infra-model" data-model={model.id}>
          <div class="infra-model-heading">
            <Icon name="folder" />
            <div>
              <h3>{model.name}</h3>
              <p>{model.runtime} · {formatBytes(model.bytes, locale)} · {model.license}</p>
            </div>
            <span class="connected-pill" class:muted={model.state !== 'ready'}
              >{l(
                (
                  {
                    ready: 'Verificado',
                    unverified: 'Pendiente de verificar',
                    verifying: 'Verificando',
                    paused: 'En pausa',
                    absent: 'Sin descargar',
                    downloading: 'Descargando',
                    corrupt: 'Integridad no válida'
                  } as Record<string, string>
                )[model.state] ?? model.state
              )}</span
            >
          </div>
          <p class="infra-secondary">
            {l('Requerido por')}: {model.requiredBy.length
              ? model.requiredBy.map(appName).join(', ')
              : l('Sin requisitos declarados')}
          </p>
          {#if ['downloading', 'verifying'].includes(model.state) || model.state === 'paused'}<div
              class="infra-progress"
            >
              <progress max={model.bytes} value={model.downloaded}></progress><span
                >{formatBytes(model.downloaded, locale)} / {formatBytes(model.bytes, locale)} · {modelPercent(
                  model.downloaded,
                  model.bytes
                )} %</span
              >
            </div>{/if}
          {#if model.error}<p class="infra-error" role="status">
              {l(infrastructureError(model.error))}
            </p>{/if}
          <div class="infra-actions">
            {#if ['downloading', 'verifying'].includes(model.state)}<button
                class="secondary-button"
                disabled={busy}
                onclick={() => run({ op: 'models_pause', id: model.id })}>{l('Pausar')}</button
              >{:else if model.state !== 'ready' && model.state !== 'corrupt'}<button
                class="primary-button"
                disabled={busy}
                onclick={() =>
                  run({ op: 'models_prepare', id: model.id, development_loopback: localHttp })}
                ><Icon name="download" />{l(
                  model.state === 'paused'
                    ? 'Reanudar'
                    : model.state === 'unverified'
                      ? 'Verificar modelo'
                      : 'Descargar'
                )}</button
              >{/if}
            <button
              class="plain-button"
              disabled={busy ||
                model.state === 'absent' ||
                ['downloading', 'verifying'].includes(model.state)}
              onclick={() => {
                removeId = model.id;
                removeDialog.showModal();
              }}>{l('Quitar')}</button
            >
          </div>
        </article>{/each}
      {#if snapshot && !snapshot.models.models.length}<div class="infra-empty">
          <Icon name="folder" size={32} />
          <h3>{l('Todavía no hay modelos publicados en este catálogo.')}</h3>
          <p>
            {l('No se ofrecen modelos ni runtimes sin metadatos firmados y licencia declarada.')}
          </p>
        </div>{/if}
      {#if error}<p class="infra-error" role="status">{error}</p>{/if}
    </section>
    <section class="infra-card infra-details">
      <div class="section-heading">
        <h2>{l('Incorporar catálogo firmado')}</h2>
        <p>
          {l('Selecciona un catálogo local y comprueba su clave editorial antes de aceptarlo.')}
        </p>
      </div>
      <label class="infra-field"
        >{l('Archivo del catálogo')}
        <div>
          <input bind:value={catalogPath} autocomplete="off" spellcheck="false" /><button
            class="secondary-button"
            onclick={() => choose('catalog', (p) => (catalogPath = p))}
            >{l('Elegir archivo')}</button
          >
        </div></label
      >
      {#if development}<div class="infra-check">
          <input type="checkbox" aria-labelledby={`${uid}-http`} bind:checked={localHttp} /><span
            id={`${uid}-http`}
            >{l('Permitir HTTP de loopback para pruebas locales (solo desarrollo).')}</span
          >
        </div>{/if}
      <div class="infra-actions">
        <button class="secondary-button" disabled={!catalogPath || busy} onclick={openCatalog}
          >{l('Revisar firma y editor')}</button
        >
      </div>
    </section>
  {:else if tab === 'backup'}
    <section class="infra-card" data-panel="backup">
      <div class="connection-title">
        <Icon name="lock" size={26} />
        <div>
          <h2>{l('Llave Soberana y respaldos')}</h2>
          <p>
            {l('Cifrado local autenticado. Tu llave permite verificar y recuperar sin conexión.')}
          </p>
        </div>
      </div>
      {#if backupRunning}<div class="infra-result" role="status">
          <Icon name="refresh" /><strong>{l('Procesando respaldo en este equipo…')}</strong>
        </div>{/if}
      <article class="infra-key">
        <div>
          <h3>{l('Llave Soberana BIP-39')}</h3>
          <p>
            {snapshot?.backup.ready
              ? l('Llave confirmada en esta sesión.')
              : l('Sin llave desbloqueada.')}{snapshot?.backup.persisted
              ? ' ' + l('Custodia en llavero nativo.')
              : ''}
          </p>
        </div>
        <div class="infra-actions">
          <button
            class="primary-button"
            disabled={busy}
            onclick={() => {
              keyMode = 'generate';
              phrase = '';
              persistKey = false;
              keyDialog.showModal();
            }}>{l('Configurar llave')}</button
          >{#if snapshot?.backup.persisted && !snapshot.backup.ready}<button
              class="secondary-button"
              disabled={busy}
              onclick={() => run({ op: 'backup_load' }, 'Llave desbloqueada desde el llavero.')}
              >{l('Desbloquear')}</button
            >{/if}{#if snapshot?.backup.ready}<button
              class="outline-button"
              disabled={busy}
              onclick={reveal}>{l('Mostrar llave')}</button
            ><button
              class="outline-button"
              disabled={busy}
              onclick={() => run({ op: 'backup_lock' })}>{l('Bloquear')}</button
            >{/if}{#if snapshot?.backup.persisted}<button
              class="outline-button"
              disabled={busy}
              onclick={() => {
                forgetKind = 'backup';
                forgetConfirmed = false;
                forgetDialog.showModal();
              }}>{l('Retirar custodia')}</button
            >{/if}
        </div>
      </article>
    </section>
    <div class="infra-split">
      <section class="infra-card">
        <h3>{l('Crear respaldo local')}</h3>
        <p>
          {l(
            'Elige una exportación de archivo. Los adaptadores automáticos de las apps se integrarán en los siguientes pasos.'
          )}
        </p>
        <label class="infra-field"
          >{l('Archivo exportado')}
          <div>
            <input bind:value={source} autocomplete="off" /><button
              class="secondary-button"
              onclick={() => choose('source', (p) => (source = p))}>{l('Elegir archivo')}</button
            >
          </div></label
        ><label class="infra-field"
          >{l('Destino .nbbackup')}
          <div>
            <input bind:value={destination} autocomplete="off" /><button
              class="secondary-button"
              onclick={() => choose('save_backup', (p) => (destination = p))}
              >{l('Elegir destino')}</button
            >
          </div></label
        >
        <div class="infra-actions">
          <button
            class="primary-button"
            disabled={!snapshot?.backup.ready || busy || backupRunning || !source || !destination}
            onclick={async () => {
              const r = await run(
                { op: 'backup_create', source, destination, app: 'nb.hub' },
                'Respaldo cifrado y autenticado creado.'
              );
              if (r) backupPath = destination;
            }}>{l('Crear .nbbackup')}</button
          >
        </div>
      </section>
      <section class="infra-card">
        <h3>{l('Verificar y restaurar')}</h3>
        <p>
          {l(
            'La restauración produce una exportación verificada; cada app conserva la importación de sus datos.'
          )}
        </p>
        <label class="infra-field"
          >{l('Archivo .nbbackup')}
          <div>
            <input bind:value={backupPath} autocomplete="off" /><button
              class="secondary-button"
              onclick={() => choose('backup', (p) => (backupPath = p))}
              >{l('Elegir archivo')}</button
            >
          </div></label
        ><label class="infra-field"
          >{l('Destino de la exportación restaurada')}
          <div>
            <input bind:value={restorePath} autocomplete="off" /><button
              class="secondary-button"
              onclick={() => choose('save_export', (p) => (restorePath = p))}
              >{l('Elegir destino')}</button
            >
          </div></label
        >
        <div class="infra-actions">
          <button
            class="outline-button"
            disabled={!snapshot?.backup.ready || !backupPath || busy}
            onclick={() =>
              run(
                { op: 'backup_verify', source: backupPath },
                'Integridad completa verificada sin conexión.'
              )}>{l('Verificar integridad')}</button
          >
          <button
            class="primary-button"
            disabled={!snapshot?.backup.ready || !backupPath || !restorePath || busy}
            onclick={() =>
              run(
                { op: 'backup_restore', source: backupPath, destination: restorePath },
                'Exportación restaurada y verificada.'
              )}>{l('Restaurar exportación')}</button
          >
        </div>
      </section>
    </div>
    {#if lastBackup}<div class="infra-result" role="status">
        <Icon name="check" />
        <div>
          <strong>{l('Contenido autenticado')}</strong>
          <p>
            {appName(lastBackup.app)} · {formatBytes(lastBackup.bytes, locale)} · {l(
              lastBackup.kind === 'user_export'
                ? 'Exportación de archivo'
                : lastBackup.kind === 'sqlite_snapshot'
                  ? 'Snapshot SQLite'
                  : 'Delta SQLite'
            )}
          </p>
          <CopyValue value={lastBackup.sha256} {locale} />
        </div>
      </div>{/if}
    {#if error}<p class="infra-error" role="status">{error}</p>{/if}
  {:else}
    <section class="infra-card" data-panel="ports">
      <div class="connection-title">
        <Icon name="monitor" size={26} />
        <div>
          <h2>NB Cloud / NB Turbo</h2>
          <p>
            {l('Infraestructura opcional. El uso local sigue siendo gratuito y no necesita token.')}
          </p>
        </div>
        <span class="connected-pill muted">{l('Remotos desconectados')}</span>
      </div>
      <p>{l('Los servicios remotos aún no están conectados.')}</p>
    </section>
    <div class="infra-split">
      <section class="infra-card">
        <h3>{l('Token anónimo')}</h3>
        <p>
          {l(
            'Sin cuenta, correo ni telemetría. Solo se comprueba el formato local, no saldo ni autenticación remota.'
          )}
        </p>
        <label class="infra-field"
          >{l('Token de 16 dígitos')}<input
            type="password"
            bind:value={token}
            autocomplete="off"
            inputmode="numeric"
            maxlength="16"
          /></label
        >
        <div class="infra-check">
          <input type="checkbox" aria-labelledby={`${uid}-tok`} bind:checked={persistToken} /><span
            id={`${uid}-tok`}>{l('Guardar en el llavero nativo')}</span
          >
        </div>
        <p>
          {snapshot?.ports.tokenPresent
            ? l('Token disponible localmente.')
            : snapshot?.ports.tokenPersisted
              ? l('Token bajo custodia; pendiente de desbloquear.')
              : l('Sin token local.')}
        </p>
        <div class="infra-actions">
          <button
            class="secondary-button"
            disabled={busy || !tokenFormat(token)}
            onclick={async () => {
              await run(
                { op: 'ports_token', token, persist: persistToken },
                'Token guardado localmente; servicios remotos desconectados.'
              );
              token = '';
            }}>{l('Guardar token')}</button
          >{#if snapshot?.ports.tokenPersisted && !snapshot.ports.tokenPresent}<button
              class="secondary-button"
              disabled={busy}
              onclick={() => run({ op: 'ports_load' }, 'Token desbloqueado desde el llavero.')}
              >{l('Desbloquear token')}</button
            >{/if}
          {#if snapshot?.ports.tokenPresent || snapshot?.ports.tokenPersisted}<button
              class="outline-button"
              disabled={busy}
              onclick={() => {
                forgetKind = 'token';
                forgetConfirmed = false;
                forgetDialog.showModal();
              }}>{l('Retirar token')}</button
            >{/if}
        </div>
      </section>
      <section class="infra-card">
        <h3>{l('Estimación previa')}</h3>
        <div class="infra-selector-row">
          <span>{l('Servicio')}</span>
          <div class="segmented" role="radiogroup" aria-label={l('Servicio')}>
            {#each [{ value: 'cloud', label: 'NB Cloud' }, { value: 'turbo', label: 'NB Turbo' }] as item}
              <button
                type="button"
                role="radio"
                aria-checked={service === item.value}
                class:chosen={service === item.value}
                onclick={() => {
                  service = item.value as 'cloud' | 'turbo';
                  estimate = null;
                }}>{item.label}</button
              >
            {/each}
          </div>
        </div>
        <div class="infra-selector-row">
          <span>{l('Aplicación')}</span>
          <MenuSelect
            label={l('Aplicación')}
            value={app}
            options={appOptions}
            onchange={(v) => {
              app = v;
              estimate = null;
            }}
          />
        </div>
        <label class="infra-field"
          >{l('Bytes previstos')}<input
            type="number"
            min="1"
            max="1000000000000"
            bind:value={bytes}
            oninput={() => (estimate = null)}
          /></label
        ><button class="secondary-button" disabled={busy || !bytes} onclick={calculate}
          >{l('Calcular estimación')}</button
        >
      </section>
    </div>
    {#if estimate}<article class="infra-estimate">
        <h3>{l('Estimación local, sin precio ni saldo remoto')}</h3>
        <p>
          {appName(estimate.app)} · {estimate.service === 'cloud' ? 'NB Cloud' : 'NB Turbo'} · {formatBytes(
            estimate.bytes,
            locale
          )}
        </p>
        <p>
          {estimate.fixedGbTier
            ? `${l('Tramo fijo')}: ${estimate.fixedGbTier} GB`
            : l('Cola efímera: sin retención remota en el contrato.')}
        </p>
        {#if estimate.offloadRecommended}<p>
            {l(
              'Se recomienda liberar espacio; no se elimina ni sube ningún archivo automáticamente.'
            )}
          </p>{/if}
        <div class="infra-check">
          <input
            type="checkbox"
            aria-labelledby={`${uid}-est`}
            bind:checked={estimateConsent}
          /><span id={`${uid}-est`}
            >{l('He revisado la estimación. Guardar solo como pendiente local.')}</span
          >
        </div>
        <button
          class="primary-button"
          disabled={busy || !estimateConsent}
          onclick={async () => {
            if (estimatedInput && estimate)
              await run(
                {
                  op: 'enqueue',
                  input: estimatedInput,
                  estimate_id: estimate.id,
                  consent: estimateConsent
                },
                'Solicitud añadida a la cola local.'
              );
            estimate = null;
          }}>{l('Añadir a cola local')}</button
        >
      </article>{/if}
    <section class="infra-card infra-queue">
      <h3>{l('Pendientes por aplicación')}</h3>
      {#if !snapshot?.ports.jobs.length}<p>
          {l('Sin solicitudes pendientes.')}
        </p>{/if}{#each snapshot?.ports.jobs ?? [] as job (job.id)}<div class="connection-row">
          <div>
            <strong>{appName(job.estimate.app)}</strong>
            <p>
              {job.estimate.service === 'cloud' ? 'NB Cloud' : 'NB Turbo'} · {formatBytes(
                job.estimate.bytes,
                locale
              )} · {l('Pendiente local')}
            </p>
          </div>
          <button
            class="plain-button"
            disabled={busy}
            onclick={() => run({ op: 'dequeue', id: job.id })}>{l('Quitar')}</button
          >
        </div>{/each}
      {#if error}<p class="infra-error" role="status">{error}</p>{/if}
    </section>
  {/if}
</div>

<dialog
  class="infra-dialog"
  bind:this={trustDialog}
  onclose={() => {
    catalog = null;
    trusted = false;
  }}
>
  <div class="infra-dialog-heading">
    <h2>{l('Revisar editor del catálogo')}</h2>
    <button class="icon-button" aria-label={l('Cerrar')} onclick={() => trustDialog.close()}
      ><Icon name="close" /></button
    >
  </div>
  <p>
    {l(
      'La firma se comprobará antes de incorporar el catálogo. Compara esta clave completa con una fuente de confianza.'
    )}
  </p>
  {#if catalog?.publisher}<CopyValue value={catalog.publisher} {locale} />{/if}
  <div class="infra-check">
    <input type="checkbox" aria-labelledby={`${uid}-trust`} bind:checked={trusted} /><span
      id={`${uid}-trust`}>{l('Confío en esta clave editorial para el catálogo de modelos.')}</span
    >
  </div>
  <button class="primary-button" disabled={!trusted || busy} onclick={acceptCatalog}
    >{l('Verificar e incorporar')}</button
  >{#if error}<p class="infra-error" role="status">{error}</p>{/if}
</dialog>
<dialog class="infra-dialog infra-key-dialog" bind:this={keyDialog} onclose={clearSecrets}>
  <div class="infra-dialog-heading">
    <h2>{l('Llave Soberana')}</h2>
    <button class="icon-button" aria-label={l('Cerrar')} onclick={() => keyDialog.close()}
      ><Icon name="close" /></button
    >
  </div>
  {#if keyMode === 'generate' || keyMode === 'import'}
    <div class="segmented dialog-tabs" role="tablist">
      <button
        type="button"
        role="tab"
        aria-selected={keyMode === 'generate'}
        class:chosen={keyMode === 'generate'}
        onclick={() => (keyMode = 'generate')}>{l('Crear nueva')}</button
      >
      <button
        type="button"
        role="tab"
        aria-selected={keyMode === 'import'}
        class:chosen={keyMode === 'import'}
        onclick={() => (keyMode = 'import')}>{l('Ya tengo una llave')}</button
      >
    </div>
    {#if keyMode === 'generate'}
      <p>
        {l(
          'Guarda tu frase fuera del equipo. Sin ella, no podrás recuperar un respaldo si pierdes la custodia local.'
        )}
      </p>
      <div class="segmented">
        {#each [12, 24] as n}<button class:chosen={words === n} onclick={() => (words = n)}
            >{n} {l('palabras')}</button
          >{/each}
      </div>
      <div class="infra-actions">
        <button class="primary-button" disabled={busy} onclick={generate}
          >{l('Generar frase')}</button
        >
      </div>
    {:else}
      <label class="infra-field"
        >{l('Frase BIP-39')}<textarea
          bind:value={importPhrase}
          autocomplete="off"
          spellcheck="false"></textarea></label
      ><button class="secondary-button" disabled={busy || !importPhrase} onclick={importKey}
        >{l('Validar frase existente')}</button
      >
    {/if}
  {:else if keyMode === 'confirm'}<p>
      {l(
        'Anota la frase en orden y vuelve a escribirla para confirmar. No se registra ni se guarda en archivos planos.'
      )}
    </p>
    {#if phrase}<ol class="infra-words">
        {#each phrase.split(' ') as word}<li>{word}</li>{/each}
      </ol>{/if}<label class="infra-field"
      >{l('Confirmar frase completa')}<textarea
        bind:value={confirmPhrase}
        autocomplete="off"
        spellcheck="false"></textarea></label
    >
    <div class="infra-check">
      <input
        type="checkbox"
        aria-labelledby={`${uid}-persist-key`}
        bind:checked={persistKey}
        disabled={snapshot?.backup.persisted}
      /><span id={`${uid}-persist-key`}>{l('Guardar opcionalmente en el llavero nativo')}</span>
    </div>
    <button class="primary-button" disabled={busy || !confirmPhrase} onclick={confirmKey}
      >{l('Confirmar y ocultar llave')}</button
    >
  {:else}<p>{l('Mantén esta frase en privado. Ciérrala al terminar.')}</p>
    <ol class="infra-words">
      {#each phrase.split(' ') as word}<li>{word}</li>{/each}
    </ol>
    <button class="secondary-button" onclick={() => keyDialog.close()}>{l('Ocultar llave')}</button>
  {/if}
  {#if error}<p class="infra-error" role="status">{error}</p>{/if}
</dialog>
<dialog class="infra-dialog" bind:this={removeDialog}>
  <h2>{l('Quitar modelo compartido')}</h2>
  <p>
    {l('Las aplicaciones que lo necesiten deberán descargarlo otra vez. No se eliminan sus datos.')}
  </p>
  <div class="infra-actions">
    <button class="secondary-button" onclick={() => removeDialog.close()}>{l('Cancelar')}</button
    ><button
      class="primary-button"
      disabled={busy}
      onclick={async () => {
        await run({ op: 'models_remove', id: removeId }, 'Modelo retirado del almacén compartido.');
        removeDialog.close();
      }}>{l('Quitar')}</button
    >
  </div>
</dialog>

<dialog
  class="infra-dialog infra-forget-dialog"
  bind:this={forgetDialog}
  onclose={() => (forgetConfirmed = false)}
>
  <h2>{l(forgetKind === 'backup' ? 'Retirar custodia de la llave' : 'Retirar token')}</h2>
  <p>
    {l(
      forgetKind === 'backup'
        ? 'La copia del llavero y la llave de esta sesión se eliminarán. Para recuperar tus respaldos necesitarás la frase BIP-39.'
        : 'El token se eliminará del llavero y de esta sesión. Necesitarás tu copia para volver a usarlo.'
    )}
  </p>
  <div class="infra-check">
    <input type="checkbox" aria-labelledby={`${uid}-forget`} bind:checked={forgetConfirmed} /><span
      id={`${uid}-forget`}
      >{l(
        forgetKind === 'backup'
          ? 'Conservo mi frase BIP-39 fuera del equipo.'
          : 'Conservo una copia del token anónimo.'
      )}</span
    >
  </div>
  <div class="infra-actions">
    <button class="secondary-button" onclick={() => forgetDialog.close()}>{l('Cancelar')}</button
    ><button
      class="primary-button"
      disabled={busy || !forgetConfirmed}
      onclick={async () => {
        const r = await run(
          { op: forgetKind === 'backup' ? 'backup_forget' : 'ports_forget' },
          forgetKind === 'backup' ? 'Custodia retirada del llavero.' : 'Token retirado.'
        );
        if (r) forgetDialog.close();
      }}>{l('Confirmar retirada')}</button
    >
  </div>
</dialog>
