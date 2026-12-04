<!--
 @component
 Icono estático del catálogo maestro; hereda el color y evita anuncio duplicado.
 @prop nombre - Geometría oficial requerida.
 @prop tamano - Lado en píxeles; por defecto 20.
 @prop etiqueta - Nombre accesible solo para iconos sin texto acompañante.
-->
<script lang="ts">
  import { ICONOS, type NombreDeIcono } from './iconos';
  interface Props {
    nombre: NombreDeIcono;
    tamano?: number;
    etiqueta?: string;
  }
  let { nombre, tamano = 20, etiqueta }: Props = $props();
  function impedirArrastre(node: SVGSVGElement) {
    node.setAttribute('draggable', 'false');
  }
</script>

<svg
  use:impedirArrastre
  class="nb-icono"
  viewBox="0 0 24 24"
  width={tamano}
  height={tamano}
  fill="none"
  stroke="currentColor"
  stroke-width="1.5"
  stroke-linecap="round"
  stroke-linejoin="round"
  role={etiqueta ? 'img' : undefined}
  aria-label={etiqueta}
  aria-hidden={etiqueta ? undefined : 'true'}
  focusable="false"
>
  {@html ICONOS[nombre]}
</svg>

<style>
  .nb-icono {
    display: block;
    flex: 0 0 auto;
  }
</style>
