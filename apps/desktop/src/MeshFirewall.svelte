<!--
 @component
 Muestra si el cortafuegos deja entrar conexiones Mesh y ofrece pedir el permiso.
 @props locale fija el idioma; aviso muestra la versión compacta; revision fuerza una nueva comprobación.
-->
<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import type { Locale } from './i18n';
  import { localize } from './messages';

  type Estado = 'abierto' | 'bloqueado' | 'sinCortafuegos' | 'desconocido';
  type Permisos = { mesh: Estado; sePuedePedir: boolean };
  let {
    locale,
    aviso = false,
    revision = ''
  }: {
    locale: Locale;
    aviso?: boolean;
    revision?: string;
  } = $props();
  let permisos = $state<Permisos | null>(null);
  let ocupado = $state(false);
  let error = $state(false);
  const l = (texto: string) => localize(locale, texto);
  const estados: Record<Estado, string> = {
    abierto: 'El cortafuegos permite NB Mesh.',
    bloqueado: 'El cortafuegos bloquea la entrada a NB Mesh.',
    sinCortafuegos: 'No se detectó un cortafuegos compatible activo.',
    desconocido: 'No se pudieron comprobar las reglas de NB Mesh.'
  };

  $effect(() => {
    void revision;
    let vigente = true;
    invoke<Permisos>('red_permisos').then(
      (resultado) => {
        if (vigente) permisos = resultado;
      },
      () => {
        if (vigente) permisos = { mesh: 'desconocido', sePuedePedir: false };
      }
    );
    return () => {
      vigente = false;
    };
  });

  async function permitir() {
    ocupado = true;
    error = false;
    try {
      error = !(await invoke<boolean>('red_permitir'));
      permisos = await invoke<Permisos>('red_permisos');
    } catch {
      error = true;
    } finally {
      ocupado = false;
    }
  }
</script>

{#if !aviso || permisos?.mesh === 'bloqueado' || (permisos?.mesh === 'desconocido' && permisos.sePuedePedir)}
  <div class="mesh-firewall" aria-live="polite">
    <p>{l(permisos ? estados[permisos.mesh] : 'Comprobando permisos de red…')}</p>
    {#if permisos?.sePuedePedir && (permisos.mesh === 'bloqueado' || permisos.mesh === 'desconocido')}
      <button type="button" class="secondary-button" onclick={permitir} disabled={ocupado}
        >{l('Permitir NB Mesh en el cortafuegos')}</button
      >
    {/if}
    {#if error}
      <p role="status">{l('No se aplicó el permiso de cortafuegos.')}</p>
    {/if}
  </div>
{/if}

<style>
  .mesh-firewall {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px 16px;
    margin: 12px 0 4px;
    padding: 12px 16px;
    border-radius: 14px;
    background: color-mix(in srgb, var(--accent, currentColor) 10%, transparent);
    border: 1px solid color-mix(in srgb, var(--accent, currentColor) 28%, transparent);
  }
  .mesh-firewall p {
    margin: 0;
    flex: 1 1 260px;
  }
</style>
