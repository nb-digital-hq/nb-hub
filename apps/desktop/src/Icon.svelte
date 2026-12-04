<!--
 @component
 Adaptador de nombres heredados del Hub al catálogo maestro, sin geometrías propias.
 @prop name - Alias estable usado por las vistas existentes.
 @prop size - Lado en píxeles; por defecto 20.
-->
<script lang="ts">
  import SuiteIcon from './SuiteIcon.svelte';
  import { ICONOS, type NombreDeIcono } from './iconos';
  let { name, size = 20 }: { name: string; size?: number } = $props();
  const aliases: Record<string, NombreDeIcono> = {
    search: 'buscar',
    fullscreen: 'pantallaCompleta',
    'fullscreen-exit': 'salirPantallaCompleta',
    'grid-small': 'cuadriculaPequena',
    'grid-large': 'cuadriculaGrande',
    list: 'lista',
    collapse: 'izquierda',
    expand: 'derecha',
    download: 'descargar',
    info: 'informacion',
    grid: 'cuadricula',
    link: 'enlace',
    qr: 'qr',
    keyboard: 'teclado',
    settings: 'ajustes',
    arrow: 'adelante',
    external: 'externo',
    check: 'comprobado',
    lock: 'candado',
    monitor: 'equipo',
    more: 'masHorizontal',
    sun: 'apariencia',
    shield: 'privacidad',
    refresh: 'reintentar',
    close: 'cerrar',
    folder: 'carpeta',
    device: 'telefono',
    chevron: 'derecha',
    warning: 'advertencia',
    plus: 'mas',
    copy: 'copiar',
    error: 'error',
    down: 'abajo',
    up: 'arriba'
  };
</script>

<SuiteIcon
  nombre={aliases[name] ?? (name in ICONOS ? (name as NombreDeIcono) : 'cuadricula')}
  tamano={size}
/>
