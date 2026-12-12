<!--
 @component
 Selector con portal fuera del lienzo y posicionamiento acotado al viewport.
 @props label nombra el control; options/value describen selección; onchange comunica cambios; variant y triggerId ajustan presentación e identificación.
-->
<script lang="ts" generics="T extends string | number">
  import { onMount, tick } from 'svelte';
  import Icon from './Icon.svelte';
  import { popupPosition } from './popup';
  let {
    label,
    options,
    value,
    onchange,
    variant = 'select',
    triggerId
  }: {
    label: string;
    options: readonly { value: T; label: string; disabled?: boolean; icon?: string }[];
    value?: T;
    onchange: (value: T) => void;
    variant?: 'select' | 'actions';
    triggerId?: string;
  } = $props();
  const id = $props.id();
  let trigger: HTMLButtonElement;
  let popup: HTMLDivElement | undefined = $state();
  let opened = $state(false);
  let active = $state(0);
  let position = $state('visibility:hidden');
  let query = '';
  let lastTyped = 0;
  const selected = $derived(options.find((option) => option.value === value));

  // La capa sale del contenedor desplazable sin exigir Popover API en motores web antiguos.
  function portal(node: HTMLDivElement) {
    (trigger.closest('dialog[open]') ?? document.body).append(node);
    return { destroy: () => node.remove() };
  }
  function close(restoreFocus = false) {
    opened = false;
    query = '';
    if (restoreFocus) trigger.focus({ preventScroll: true });
  }
  async function revealActive() {
    await tick();
    const option = popup?.querySelector<HTMLElement>(`[data-index="${active}"]`);
    if (!popup || !option) return;
    // Desplazar solo la lista: scrollIntoView también puede mover ancestros en WebKitGTK.
    const item = option.getBoundingClientRect();
    const bounds = popup.getBoundingClientRect();
    if (item.top < bounds.top + 5) popup.scrollTop -= bounds.top + 5 - item.top;
    else if (item.bottom > bounds.bottom - 5) popup.scrollTop += item.bottom - bounds.bottom + 5;
    if (variant === 'actions') option.focus({ preventScroll: true });
  }
  async function open() {
    const chosen = options.findIndex((option) => option.value === value && !option.disabled);
    active =
      chosen >= 0
        ? chosen
        : Math.max(
            0,
            options.findIndex((option) => !option.disabled)
          );
    window.dispatchEvent(new CustomEvent('nb-popup-open', { detail: id }));
    position = 'visibility:hidden';
    opened = true;
    await tick();
    if (!opened || !popup) return;
    const rect = trigger.getBoundingClientRect();
    const { left, top, width, height } = popupPosition(
      rect,
      popup.scrollWidth + 2,
      popup.scrollHeight,
      innerWidth,
      innerHeight
    );
    position = `left:${left}px;top:${top}px;width:${width}px;max-height:${height}px`;
    await revealActive();
  }
  function choose(index: number) {
    const option = options[index];
    if (!option || option.disabled) return;
    close(true);
    onchange(option.value);
  }
  function keydown(event: KeyboardEvent) {
    if (event.key === 'Tab') {
      close(variant === 'actions');
      return;
    }
    if (event.key === 'Escape' && opened) {
      event.preventDefault();
      event.stopPropagation();
      close(true);
      return;
    }
    if (['Enter', ' '].includes(event.key)) {
      event.preventDefault();
      if (opened) choose(active);
      else void open();
      return;
    }
    if (['ArrowDown', 'ArrowUp', 'Home', 'End'].includes(event.key)) {
      event.preventDefault();
      if (!opened) {
        void open();
        return;
      }
      const enabled = options
        .map((option, index) => (option.disabled ? -1 : index))
        .filter((index) => index >= 0);
      if (!enabled.length) return;
      const current = enabled.indexOf(active);
      active =
        event.key === 'Home'
          ? enabled[0]
          : event.key === 'End'
            ? enabled[enabled.length - 1]
            : enabled[
                (current + (event.key === 'ArrowDown' ? 1 : -1) + enabled.length) % enabled.length
              ];
      void revealActive();
      return;
    }
    if (opened && event.key.length === 1 && !event.ctrlKey && !event.metaKey && !event.altKey) {
      const now = Date.now();
      query = (now - lastTyped < 600 ? query : '') + event.key;
      lastTyped = now;
      const normalize = (text: string) =>
        text
          .normalize('NFD')
          .replace(/\p{M}/gu, '')
          .toLocaleLowerCase(document.documentElement.lang || 'es');
      const found = options.findIndex(
        (option) => !option.disabled && normalize(option.label).startsWith(normalize(query))
      );
      if (found >= 0) {
        active = found;
        void revealActive();
      }
      event.preventDefault();
    }
  }
  onMount(() => {
    const outside = (event: PointerEvent) => {
      if (
        opened &&
        event.target instanceof Node &&
        !trigger.contains(event.target) &&
        !popup?.contains(event.target)
      )
        close();
    };
    const changed = (event: Event) => {
      if (opened && (!(event.target instanceof Node) || !popup?.contains(event.target))) close();
    };
    const otherOpened = (event: Event) => {
      if ((event as CustomEvent<string>).detail !== id) close();
    };
    window.addEventListener('nb-popup-open', otherOpened);
    document.addEventListener('pointerdown', outside, true);
    window.addEventListener('resize', changed);
    window.addEventListener('scroll', changed, true);
    return () => {
      window.removeEventListener('nb-popup-open', otherOpened);
      document.removeEventListener('pointerdown', outside, true);
      window.removeEventListener('resize', changed);
      window.removeEventListener('scroll', changed, true);
    };
  });
</script>

<div class="desktop-select">
  <button
    id={triggerId}
    class="select-trigger"
    class:icon-trigger={variant === 'actions'}
    type="button"
    disabled={options.length === 0}
    role={variant === 'actions' ? undefined : 'combobox'}
    aria-label={label}
    title={variant === 'actions' ? label : undefined}
    aria-haspopup={variant === 'actions' ? 'menu' : 'listbox'}
    aria-expanded={opened}
    aria-controls={id}
    aria-activedescendant={opened && variant === 'select' ? `${id}-${active}` : undefined}
    bind:this={trigger}
    onclick={() => (opened ? close() : void open())}
    onkeydown={keydown}
    onblur={(event) => {
      if (!(event.relatedTarget instanceof Node) || !popup?.contains(event.relatedTarget)) close();
    }}
  >
    {#if variant === 'actions'}<Icon name="more" />{:else}<span>{selected?.label ?? label}</span
      ><Icon name={opened ? 'up' : 'down'} size={16} />{/if}
  </button>
  {#if opened}
    <div
      {id}
      class="select-popup"
      role={variant === 'actions' ? 'menu' : 'listbox'}
      onkeydown={variant === 'actions' ? keydown : undefined}
      onfocusout={(event) => {
        if (
          variant === 'actions' &&
          event.relatedTarget !== trigger &&
          (!(event.relatedTarget instanceof Node) || !popup?.contains(event.relatedTarget))
        )
          close();
      }}
      aria-label={label}
      bind:this={popup}
      use:portal
      style={position}
    >
      {#each options as option, index (option.value)}
        <button
          id={`${id}-${index}`}
          type="button"
          role={variant === 'actions' ? 'menuitem' : 'option'}
          disabled={option.disabled}
          tabindex="-1"
          class="select-option"
          class:selected={variant === 'select' && value === option.value}
          class:highlighted={active === index}
          aria-selected={variant === 'select' ? value === option.value : undefined}
          data-value={option.value}
          data-index={index}
          onpointerdown={(event) => event.preventDefault()}
          onpointermove={() => (active = index)}
          onclick={() => choose(index)}
          ><span
            >{#if option.icon}<Icon name={option.icon} size={18} />{/if}{option.label}</span
          >{#if variant === 'select' && value === option.value}<Icon
              name="check"
              size={16}
            />{/if}</button
        >
      {/each}
    </div>
  {/if}
</div>

<style>
  .desktop-select {
    display: inline-flex;
    min-width: 0;
  }
  .select-trigger {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--nb-espacio-3);
    min-height: 2.375rem;
    max-width: 100%;
    padding: 0 var(--nb-espacio-4);
    border: var(--nb-borde-control);
    border-radius: var(--nb-radio-control);
    background: var(--m3c-surface-container);
    color: var(--m3c-on-surface);
    font-size: var(--nb-texto-sm);
    font-weight: 500;
  }
  .select-trigger > span {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .select-trigger:not(.icon-trigger) :global(svg) {
    color: var(--m3c-on-surface-variant);
  }
  .select-trigger:hover {
    background: var(--m3c-surface-container-high);
    border-color: var(--m3c-outline);
  }
  .select-trigger[aria-expanded='true'] {
    border-color: var(--m3c-primary);
  }
  .select-popup {
    position: fixed;
    z-index: 30;
    display: flex;
    flex-direction: column;
    gap: 2px;
    overflow-y: auto;
    overflow-x: hidden;
    box-sizing: border-box;
    max-width: calc(100vw - 16px);
    overscroll-behavior: contain;
    padding: 6px;
    border: var(--nb-borde-flotante);
    border-radius: var(--nb-radio-popover);
    background: var(--m3c-surface-container-high);
    color: var(--m3c-on-surface);
    box-shadow: var(--nb-sombra-flotante);
  }
  .select-option {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 16px;
    flex-shrink: 0;
    min-height: 34px;
    padding: 8px 12px;
    border-radius: var(--nb-radio-control);
    text-align: left;
    font-size: 13px;
    line-height: 1.4;
  }
  .select-option:focus-visible {
    outline: 2px solid var(--accent);
    outline-offset: -2px;
  }
  .select-option > span {
    display: flex;
    align-items: center;
    gap: 10px;
    flex: 1;
    white-space: nowrap;
  }
  .select-option.highlighted {
    background: var(--m3c-surface-container-highest);
  }
  .select-option.selected {
    background: var(--m3c-secondary-container);
    color: var(--m3c-on-secondary-container);
    font-weight: 600;
  }
  .select-option.selected.highlighted {
    background: color-mix(
      in srgb,
      var(--m3c-on-secondary-container) 8%,
      var(--m3c-secondary-container)
    );
  }
  .icon-trigger {
    width: 36px;
    height: 36px;
    min-height: 36px;
    padding: 8px;
    border: 0;
    border-radius: var(--nb-radio-control);
    background: transparent;
    color: var(--m3c-on-surface-variant);
  }
  :global(:root[data-style='cupertino']) .select-option.selected {
    background: var(--m3c-primary);
    color: var(--m3c-on-primary);
  }
  :global(:root[data-style='cupertino']) .select-option.selected.highlighted {
    background: color-mix(in srgb, var(--m3c-on-primary) 10%, var(--m3c-primary));
  }
  :global(:root[data-style='fluent']) .select-option {
    position: relative;
  }
  :global(:root[data-style='fluent']) .select-option.selected {
    background: color-mix(in srgb, var(--m3c-on-surface) 8%, transparent);
    color: var(--m3c-on-surface);
  }
  :global(:root[data-style='fluent']) .select-option.selected::before {
    content: '';
    position: absolute;
    left: 2px;
    top: 50%;
    transform: translateY(-50%);
    width: 3px;
    height: 16px;
    border-radius: 999px;
    background: var(--m3c-primary);
  }
</style>
