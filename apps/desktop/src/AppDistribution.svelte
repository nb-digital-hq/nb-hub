<!--
 @component
 Presenta progreso y errores dentro de la tarjeta de su app, sin bandas globales.
 @props id, status, problem y localJob pertenecen a una app; disabled/locale controlan presentación; callbacks onpause/oncontinue/ondiscard/onreset/oncheck/ondismiss delegan operaciones.
-->
<script lang="ts">
  import type { AppId, DistributionView } from './ipc';
  import type { Locale } from './i18n';
  import { localize } from './messages';
  import { ownJob, downloadProgress, type AppProblem, type JobKind } from './app-operation';
  let {
    id,
    status,
    problem,
    localJob,
    disabled,
    locale,
    onpause,
    oncontinue,
    ondiscard,
    onreset,
    oncheck,
    ondismiss
  }: {
    id: AppId;
    status: DistributionView | null;
    problem: AppProblem | null;
    localJob: JobKind | null;
    disabled: boolean;
    locale: Locale;
    onpause: () => void;
    oncontinue: () => void;
    ondiscard: () => void;
    onreset: () => void;
    oncheck: () => void;
    ondismiss: () => void;
  } = $props();
  const l = (s: string) => localize(locale, s);
  const job = $derived(ownJob(id, status, localJob));
  const progress = $derived(
    job?.progress ? downloadProgress(job.progress.bytes, job.progress.total) : null
  );
  const verifying = $derived(
    job?.kind === 'prepare' && progress && progress.total > 0 && progress.bytes >= progress.total
  );
  const pending = $derived(
    !!status?.prepared &&
      status.package &&
      ['partial', 'absent', 'ready'].includes(status.package.state)
  );
  const mb = (n: number) => (n / 1_000_000).toLocaleString(locale, { maximumFractionDigits: 1 });
</script>

{#if job || problem || pending || status?.package?.state === 'corrupt' || status?.updateAvailable || (status?.metadata && !status.metadata.fresh)}
  <div
    class="app-operation"
    class:has-error={!!problem || status?.package?.state === 'corrupt'}
    data-operation={job?.kind ??
      (problem ? 'error' : pending ? 'pending' : (status?.package?.state ?? 'offer'))}
  >
    {#if job}
      <div class="operation-copy" role="status">
        <strong
          >{l(
            job.kind === 'catalog'
              ? 'Buscando actualizaciones…'
              : job.kind === 'prepare'
                ? verifying
                  ? 'Verificando la descarga…'
                  : 'Descargando…'
                : job.kind === 'install'
                  ? 'Instalando y verificando…'
                  : job.kind === 'uninstall'
                    ? 'Quitando la copia administrada…'
                    : job.kind === 'discard'
                      ? 'Retirando la descarga…'
                      : 'Comprobando…'
          )}</strong
        >
        {#if progress && progress.total > 0}
          <progress
            value={Math.min(progress.bytes, progress.total)}
            max={progress.total}
            aria-label={l('Progreso de descarga')}
          ></progress>
          <small>{mb(progress.bytes)} / {mb(progress.total)} MB · {progress.percent} %</small>
        {:else}<progress aria-label={l('Operación en curso')}></progress>{/if}
      </div>
      {#if job.kind === 'prepare'}<div class="operation-actions">
          <button class="plain-button" disabled={!!verifying} onclick={onpause}
            >{l('Pausar')}</button
          >
        </div>{/if}
    {:else if problem}
      <div class="operation-copy" role="status">
        <strong>{l('No se pudo completar la operación.')}</strong>
        <p>{l(problem.text)}</p>
      </div>
      <div class="operation-actions">
        {#if problem.code === 'PACKAGE_PREPARATION_INVALID'}<button
            class="plain-button"
            {disabled}
            onclick={onreset}>{l('Descartar preparación')}</button
          >{/if}
        {#if status?.package?.state === 'corrupt'}<button
            class="plain-button"
            {disabled}
            onclick={ondiscard}>{l('Descartar descarga')}</button
          >{/if}
        <button class="plain-button" {disabled} onclick={ondismiss}>{l('Cerrar aviso')}</button>
      </div>
    {:else if status?.package?.state === 'corrupt'}
      <div class="operation-copy" role="status">
        <strong>{l('Descarga dañada')}</strong>
        <p>{l('La descarga no supera la verificación. Descártala para volver a descargarla.')}</p>
      </div>
      <div class="operation-actions">
        <button class="plain-button" {disabled} onclick={ondiscard}
          >{l('Descartar descarga')}</button
        >
      </div>
    {:else if pending}
      <div class="operation-copy" role="status">
        <strong>{l('Instalación pendiente')} · {status?.prepared?.version}</strong>
        <p>
          {l(
            status?.package?.state === 'ready'
              ? 'Descarga verificada. Puedes continuar con la instalación.'
              : 'Puedes continuar desde donde quedó la descarga.'
          )}
        </p>
      </div>
      <div class="operation-actions">
        <button class="primary-button" {disabled} onclick={oncontinue}>{l('Continuar')}</button
        ><button class="plain-button" {disabled} onclick={ondiscard}
          >{l('Descartar descarga')}</button
        >
      </div>
    {:else if status?.metadata && !status.metadata.fresh}
      <div class="operation-copy">
        <p>{l('Comprueba las actualizaciones para instalar una versión disponible.')}</p>
      </div>
      <div class="operation-actions">
        <button class="plain-button" {disabled} onclick={oncheck}>{l('Comprobar')}</button>
      </div>
    {:else if status?.updateAvailable}
      <div class="operation-copy">
        <strong>{l('Actualización disponible')} · {status.offer?.version}</strong><small
          >{status.installation?.state === 'installed' ? status.installation.version : ''} → {status
            .offer?.version}</small
        >
      </div>
      <div class="operation-actions">
        <button class="primary-button" {disabled} onclick={oncontinue}>{l('Actualizar')}</button>
      </div>
    {/if}
  </div>
{/if}
