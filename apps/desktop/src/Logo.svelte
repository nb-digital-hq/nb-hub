<!--
 @component
 Marca oficial de NB Hub sin alterar el SVG ni sus colores.
 @props Sin props; --logo-tamano establece el tamaño del marco.
-->
<img class="logo" src="/icons/NB_Hub.svg" alt="" draggable="false" />

<style>
  .logo {
    display: block;
    flex-shrink: 0;
    width: var(--logo-tamano, 4.5rem);
    height: var(--logo-tamano, 4.5rem);
    object-fit: contain;
    border-radius: var(--nb-radio-pleno);
  }
</style>
