<!--
 @component
 Candidato firmado de actualización propia y confirmación explícita antes de instalar.
 @props locale selecciona idioma; onnotice comunica progreso y fallos al toast común.
-->
<script lang="ts">
  import { onMount } from 'svelte';
  import Icon from './Icon.svelte';
  import { localize } from './messages';
  import * as api from './ipc';
  let {
    locale = 'es',
    onnotice
  }: {
    locale?: import('./i18n').Locale;
    onnotice: (text: string, variant: 'info' | 'success' | 'error') => void;
  } = $props();
  const l = (message: string) => localize(locale, message);
  let status = $state<api.HubUpdateStatus | null>(null);
  let pending = $state(false);
  let confirmation: HTMLDialogElement;
  let alive = true;
  const busy = $derived(
    pending || status?.phase === 'downloading' || status?.phase === 'installing'
  );
  const errors: Record<string, string> = {
    HUB_UPDATE_UNAVAILABLE:
      'No se pudo consultar el canal de NB Hub. Si la publicación es privada, puedes descargar el paquete desde tu cuenta y elegir su catálogo de actualización.',
    HUB_UPDATE_SIGNATURE_INVALID:
      'El paquete no supera la verificación de firma o no corresponde a la versión anunciada. No se instaló.',
    HUB_UPDATE_UNSUPPORTED:
      'Esta compilación no proviene de un formato instalable compatible con la autoactualización.',
    HUB_UPDATE_NOT_NEWER: 'Ese paquete no es más reciente que la versión actual.',
    HUB_UPDATE_FILE_INVALID:
      'No se pudo leer el paquete. El catálogo y el instalador deben estar en la misma carpeta.',
    HUB_UPDATE_MANIFEST_INVALID:
      'El catálogo no es válido o no incluye un paquete compatible con este equipo.',
    HUB_UPDATE_SOURCE_INVALID: 'El catálogo anuncia una descarga ajena al canal oficial de NB Hub.',
    HUB_UPDATE_TOO_LARGE: 'La descarga supera el tamaño permitido. No se instaló.',
    HUB_UPDATE_BUSY: 'Hay otra operación en curso. Espera a que termine.',
    HUB_UPDATE_HOST_BUSY:
      'No se pudo detener el servicio local con seguridad. No se inició la instalación.',
    HUB_UPDATE_INSTALL_FAILED:
      'No se pudo completar la instalación. Revisa los permisos del sistema antes de volver a intentarlo.'
  };
  async function run(task: () => Promise<unknown>) {
    if (busy) return;
    pending = true;
    try {
      await task();
    } catch (cause) {
      if (alive)
        onnotice(
          l(errors[String(cause)] ?? 'No se pudo completar la actualización de NB Hub.'),
          'error'
        );
    } finally {
      if (alive) {
        pending = false;
        try {
          status = await api.hubUpdateStatus();
        } catch {
          /* Conservar el estado ya observado. */
        }
      }
    }
  }
  onMount(() => {
    alive = true;
    void api
      .hubUpdateStatus()
      .then((value) => {
        if (alive) status = value;
      })
      .catch(() => {
        if (alive) onnotice(l('No se pudo consultar el estado de NB Hub.'), 'error');
      });
    const timer = setInterval(() => {
      if (busy)
        void api
          .hubUpdateStatus()
          .then((value) => {
            if (alive) status = value;
          })
          .catch(() => {});
    }, 500);
    return () => {
      alive = false;
      clearInterval(timer);
    };
  });
  function install() {
    confirmation.close();
    void run(api.installHubUpdate);
  }
</script>

<section class="settings-section" aria-labelledby="hub-update-title">
  <div class="section-heading">
    <h2 id="hub-update-title">{l('Actualizaciones')}</h2>
    <p>
      {l('NB Hub administra sus propias actualizaciones, además de las aplicaciones compatibles.')}
    </p>
  </div>
  <div class="update-summary marca">
    <img src="/icons/NB_Hub.svg" alt="" draggable="false" />
    <div>
      <strong>NB Hub</strong>
      <span>{status ? `${l('Versión')} ${status.currentVersion}` : l('Consultando versión…')}</span>
    </div>
  </div>
  {#if status?.supported === false}<p class="setting-help">
      {l(
        'Estás usando una compilación local. La instalación automática se habilita al ejecutar un paquete compatible de NB Hub.'
      )}
    </p>{/if}
  <p class="setting-help">
    {l(
      'La búsqueda es manual. Los paquetes se verifican con la firma de NB Hub antes de instalarlos.'
    )}
  </p>
  {#if status?.phase === 'current'}<p class="update-result" role="status">
      {l('El canal consultado no ofrece una versión más reciente.')}
    </p>{/if}
  {#if status?.version}<p class="update-result" role="status">
      {status.phase === 'ready'
        ? l('Paquete verificado')
        : status.phase === 'installing'
          ? l('Instalando')
          : l('Versión disponible')} · {status.version}
    </p>{/if}
  {#if status?.phase === 'downloading'}<div role="status">
      <p class="setting-help">{l('Descargando y verificando el paquete…')}</p>
      <progress
        class="update-progress"
        aria-label={l('Descarga de NB Hub')}
        value={status.total ? status.bytes : undefined}
        max={status.total ?? 1}
      ></progress>
    </div>{/if}
  <div class="update-actions">
    {#if status?.phase === 'ready'}
      <button class="primary-button" disabled={busy} onclick={() => confirmation.showModal()}
        ><Icon name="refresh" size={18} />{l('Instalar y reiniciar')}</button
      >
    {:else if status?.version}
      <button
        class="primary-button"
        disabled={busy || !status.supported}
        onclick={() =>
          void run(async () => {
            status = await api.prepareHubUpdate();
          })}><Icon name="download" size={18} />{l('Descargar y verificar')}</button
      >
    {/if}
    <button
      class="secondary-button"
      disabled={busy || !status || status.phase === 'ready'}
      onclick={() =>
        void run(async () => {
          status = await api.checkHubUpdate();
        })}
      ><Icon name="refresh" size={18} />{pending && status?.phase !== 'downloading'
        ? l('Comprobando…')
        : l('Comprobar actualizaciones')}</button
    >
    <button
      class="outline-button"
      disabled={busy || !status?.supported}
      onclick={() =>
        void run(async () => {
          const selected = await api.chooseHubUpdate();
          if (selected) status = selected;
        })}><Icon name="folder" size={18} />{l('Elegir paquete firmado')}</button
    >
  </div>
</section>
<dialog class="modal" bind:this={confirmation} aria-labelledby="hub-update-confirm-title">
  <h2 id="hub-update-confirm-title">{l('Actualizar NB Hub')}</h2>
  <p>
    {l(
      'Se instalará la versión {version} y NB Hub se reiniciará. Sus conexiones locales se interrumpirán durante el cambio. Las otras aplicaciones conservan sus datos y siguen funcionando.'
    ).replace('{version}', status?.version ?? '')}
  </p>
  <p class="setting-help">
    {l('El sistema puede solicitar permisos para reemplazar los archivos del programa.')}
  </p>
  <div class="modal-actions">
    <button class="plain-button" onclick={() => confirmation.close()}>{l('Cancelar')}</button
    ><button class="primary-button" onclick={install}>{l('Instalar y reiniciar')}</button>
  </div>
</dialog>
