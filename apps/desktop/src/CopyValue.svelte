<!--
 @component
 Valor técnico seleccionable y copia explícita con confirmación accesible.
 @prop value - Valor público mostrado; nunca recibe credenciales ni frases privadas.
 @prop locale - Idioma del control y de los avisos.
-->
<script lang="ts">
  import Icon from './Icon.svelte';
  import { notificar } from './notificaciones.svelte';
  import { translate, type Locale } from './i18n';
  let { value, locale }: { value: string; locale: Locale } = $props();
  async function copiar() {
    try {
      await navigator.clipboard.writeText(value);
      notificar.exito(translate(locale, 'copied'));
    } catch {
      notificar.error(translate(locale, 'copyFailed'));
    }
  }
</script>

<span class="copy-value"
  ><code data-menu-nativo="true">{value}</code><button
    class="icon-button"
    aria-label={translate(locale, 'copy')}
    title={translate(locale, 'copy')}
    onclick={copiar}><Icon name="copy" size={16} /></button
  ></span
>
