<!--
 @component
 Cola de avisos con regiones accesibles, cierre y pausa durante lectura.
 @prop locale - Idioma de las regiones y el botón de cierre.
-->
<script lang="ts">
  import { onDestroy } from 'svelte';
  import type { ClaseDeNotificacion } from './notificaciones';
  import { notificaciones } from './notificaciones.svelte';
  import { translate, type Locale } from './i18n';

  import Icon from './SuiteIcon.svelte';
  import type { NombreDeIcono } from './iconos';

  let { locale }: { locale: Locale } = $props();
  const t = $derived({
    cerrar: translate(locale, 'closeNotice'),
    region: translate(locale, 'notices'),
    regionFallos: translate(locale, 'errors')
  });

  const ICONO: Readonly<Record<ClaseDeNotificacion, NombreDeIcono>> = {
    exito: 'comprobado',
    error: 'error',
    informacion: 'informacion'
  };

  onDestroy(() => notificaciones.vaciar());
  const lista = $derived(notificaciones.lista);
  const educadas = $derived(lista.filter((n) => n.clase !== 'error'));
  const urgentes = $derived(lista.filter((n) => n.clase === 'error'));
</script>

{#snippet pila(avisos: typeof lista, rol: 'status' | 'log', etiqueta: string)}
  <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
  <div
    class="pila"
    role={rol}
    aria-live={rol === 'log' ? 'assertive' : 'polite'}
    aria-label={etiqueta}
    onmouseenter={() => notificaciones.pausar(true, `${rol}-puntero`)}
    onmouseleave={() => notificaciones.pausar(false, `${rol}-puntero`)}
    onfocusin={() => notificaciones.pausar(true, `${rol}-foco`)}
    onfocusout={(event) => {
      if (!event.currentTarget.contains(event.relatedTarget as Node | null))
        notificaciones.pausar(false, `${rol}-foco`);
    }}
  >
    {#each avisos as aviso (aviso.id)}
      <div class="aviso" data-clase={aviso.clase}>
        <span class="icono" aria-hidden="true"
          ><Icon nombre={ICONO[aviso.clase]} tamano={18} /></span
        >
        <span class="texto">
          <span class="mensaje">
            {aviso.mensaje}
            {#if aviso.veces > 1}
              <span class="veces">×{aviso.veces}</span>
            {/if}
          </span>
          {#if aviso.detalle}
            <span class="detalle" data-menu-nativo="true">{aviso.detalle}</span>
          {/if}
        </span>
        <button
          class="cerrar"
          type="button"
          aria-label={t.cerrar}
          onclick={() => notificaciones.cerrar(aviso.id)}
        >
          <Icon nombre="cerrar" tamano={14} />
        </button>
      </div>
    {/each}
  </div>
{/snippet}

<div class="avisos">
  {@render pila(educadas, 'status', t.region)}
  {@render pila(urgentes, 'log', t.regionFallos)}
</div>

<style>
  /*
   * Fijo respecto a la ventana: en la vista de reproducción la carcasa cambia de
   * forma, y un aviso que viviera dentro de ella se movería con ella.
   * `pointer-events: none` en el contenedor para que la columna vacía no se coma
   * los clics del contenido de debajo.
   */
  /* Al centro, sobre los controles: la esquina la usa el progreso de la importación. */
  .avisos {
    position: fixed;
    left: 50%;
    bottom: var(--nb-espacio-5);
    z-index: 2100;
    display: flex;
    flex-direction: column;
    align-items: center;
    translate: -50% 0;
    gap: var(--nb-espacio-2);
    max-width: min(26rem, calc(100vw - 2 * var(--nb-espacio-5)));
    pointer-events: none;
  }

  .pila {
    display: flex;
    flex-direction: column;
    gap: var(--nb-espacio-2);
    width: 100%;
  }

  /*
   * El color va en el borde y en el icono, nunca en el fondo: así el contraste
   * del texto es el del resto de la aplicación en los 100 temas.
   */
  .aviso {
    display: flex;
    align-items: flex-start;
    gap: var(--nb-espacio-3);
    padding: var(--nb-espacio-3);
    border: 1px solid var(--m3c-outline-variant);
    border-left: 3px solid var(--m3c-outline);
    border-radius: var(--nb-radio-tarjeta);
    background: var(--m3c-surface-container-high);
    color: var(--m3c-on-surface);
    box-shadow: var(--nb-sombra-flotante);
    pointer-events: auto;
    animation: entra var(--nb-duracion-media) var(--nb-curva);
  }

  .aviso[data-clase='exito'] {
    border-left-color: var(--m3c-primary);
  }

  .aviso[data-clase='error'] {
    border-left-color: var(--m3c-error);
  }

  .icono {
    display: flex;
    flex: 0 0 auto;
    color: var(--m3c-on-surface-variant);
  }

  .aviso[data-clase='exito'] .icono {
    color: var(--m3c-primary);
  }

  .aviso[data-clase='error'] .icono {
    color: var(--m3c-error);
  }

  .texto {
    display: flex;
    flex-direction: column;
    gap: var(--nb-espacio-1);
    min-width: 0;
    flex: 1 1 auto;
  }

  .mensaje {
    font-size: var(--nb-texto-sm);
    line-height: 1.4;
    overflow-wrap: anywhere;
  }

  .veces {
    margin-left: var(--nb-espacio-1);
    color: var(--m3c-on-surface-variant);
    font-size: var(--nb-texto-xs);
    font-variant-numeric: tabular-nums;
  }

  .detalle {
    color: var(--m3c-on-surface-variant);
    font-size: var(--nb-texto-xs);
    overflow-wrap: anywhere;
    user-select: text;
    -webkit-user-select: text;
  }

  .cerrar {
    display: grid;
    place-items: center;
    flex: 0 0 auto;
    width: 1.5rem;
    height: 1.5rem;
    padding: 0;
    border: none;
    border-radius: var(--nb-radio-pleno);
    background: transparent;
    color: var(--m3c-on-surface-variant);
    cursor: pointer;
  }

  .cerrar:hover {
    background: var(--m3c-surface-container-highest);
    color: var(--m3c-on-surface);
  }

  @keyframes entra {
    from {
      opacity: 0;
      transform: translateY(12px);
    }
    to {
      opacity: 1;
      transform: translateY(0);
    }
  }

  @media (prefers-reduced-motion: reduce) {
    .aviso {
      animation: none;
    }
  }
</style>
