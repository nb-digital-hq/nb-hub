<!--
 @component
 Carcasa fija con lienzo desplazable, buscador global y controles nativos.
 @props ui, view y ready describen la carcasa; query es enlazable; onview, onupdates, oncollapse, onrefresh y onerror son acciones; children aporta el contenido.
-->
<script lang="ts">
  import { desplazamiento } from './memoria';
  import { onMount, type Snippet } from 'svelte';
  import { invoke } from '@tauri-apps/api/core';
  import Icon from './Icon.svelte';
  import Logo from './Logo.svelte';
  import { APPS } from './catalog';
  import type { InterfacePreferences, View } from './interface';
  import { translate, type Message } from './i18n';
  import { localize } from './messages';
  let {
    ui,
    view,
    ready,
    query = $bindable(''),
    onview,
    oncollapse,
    onupdates,
    onrefresh,
    onerror,
    children
  }: {
    ui: InterfacePreferences;
    view: View;
    ready: boolean;
    query?: string;
    onview: (view: View) => void;
    oncollapse: () => void;
    onupdates: () => void;
    onrefresh: () => void;
    onerror: () => void;
    children: Snippet;
  } = $props();
  const t = (key: Message) => translate(ui.locale, key);
  let width = $state(1280);
  let fullscreen = $state(false);
  let changingFullscreen = false;
  let search: HTMLInputElement;
  let searching = $state(false);
  const results = $derived(
    [
      {
        label: t('apps'),
        action: () => {
          onview('apps');
          query = '';
        }
      },
      {
        label: t('connections'),
        action: () => {
          onview('connections');
          query = '';
        }
      },
      {
        label: t('settings'),
        action: () => {
          onview('settings');
          query = '';
        }
      },
      {
        label: t('updates'),
        action: () => {
          onupdates();
          query = '';
        }
      },
      {
        label: t('refresh'),
        action: () => {
          onrefresh();
          query = '';
        }
      },
      {
        label: t('fullscreen'),
        action: () => {
          void setFullscreen(!fullscreen);
          query = '';
        }
      },
      {
        label: localize(ui.locale, 'Recursos'),
        action: () => {
          onview('resources');
          query = '';
        }
      },
      ...APPS.map(({ name: label }) => ({
        label,
        action: () => {
          onview('apps');
          query = label;
        }
      }))
    ].filter((item) =>
      item.label.toLocaleLowerCase(ui.locale).includes(query.toLocaleLowerCase(ui.locale))
    )
  );
  const rail = $derived(ui.sidebarCollapsed || width < 1080);
  const compact = $derived(width < 816);
  async function setFullscreen(enabled: boolean) {
    if (changingFullscreen) return;
    changingFullscreen = true;
    try {
      fullscreen = await invoke<boolean>('set_fullscreen', { enabled });
    } catch {
      onerror();
    } finally {
      changingFullscreen = false;
    }
  }
  async function syncFullscreen() {
    try {
      fullscreen = await invoke<boolean>('fullscreen_state');
    } catch {
      /* El cambio explícito informa errores. */
    }
  }
  function keydown(event: KeyboardEvent) {
    if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === 'k') {
      event.preventDefault();
      searching = true;
      search.focus();
      search.select();
    } else if (event.key === 'F11') {
      event.preventDefault();
      void setFullscreen(!fullscreen);
    } else if (
      event.key === 'Escape' &&
      fullscreen &&
      !event.defaultPrevented &&
      !document.querySelector('dialog[open], .select-popup')
    ) {
      event.preventDefault();
      void setFullscreen(false);
    }
  }
  function contextmenu(event: MouseEvent) {
    if (
      !(event.target instanceof Element) ||
      !event.target.closest('input, textarea, [contenteditable="true"], [data-menu-nativo="true"]')
    )
      event.preventDefault();
  }
  function dragstart(event: DragEvent) {
    if (!(event.target instanceof Element) || !event.target.closest('[draggable="true"]'))
      event.preventDefault();
  }
  onMount(() => {
    void syncFullscreen();
  });
</script>

<svelte:window
  onkeydown={keydown}
  oncontextmenu={contextmenu}
  ondragstart={dragstart}
  onpointerdown={(event) => {
    if (!(event.target instanceof Element) || !event.target.closest('.global-search'))
      searching = false;
  }}
  onresize={syncFullscreen}
  onfocus={syncFullscreen}
/>
<a class="skip-link" href="#content">{t('skip')}</a>
<div class="workspace" class:sidebar-collapsed={rail} bind:clientWidth={width}>
  <aside class="sidebar">
    <div class="brand" aria-label="NB Hub">
      <span class="brand-symbol"><Logo /></span>
    </div>
    <nav id="sidebar-navigation" aria-label={t('navigation')}>
      {#each [{ title: 'navExplore', items: [{ id: 'apps', icon: 'grid', key: 'apps' }, { id: 'connections', icon: 'link', key: 'connections' }] }, { title: 'navSystem', items: [{ id: 'resources', icon: 'folder', key: 'resources' }] }] as group}
        <section class="nav-section">
          <h2 class="rotulo">{t(group.title as Message)}</h2>
          <div class="nav-list">
            {#each group.items as item}
              {@const label =
                item.key === 'resources' ? localize(ui.locale, 'Recursos') : t(item.key as Message)}
              <button
                class:active={view === item.id}
                aria-current={view === item.id ? 'page' : undefined}
                aria-label={label}
                title={rail ? label : undefined}
                onclick={() => onview(item.id as View)}
                ><span class="nav-icon"><Icon name={item.icon} size={20} /></span><span
                  class="nav-label">{label}</span
                ></button
              >
            {/each}
          </div>
        </section>
      {/each}
    </nav>
    <div class="sidebar-bottom">
      <button
        class="preferences-link"
        class:active={view === 'settings'}
        aria-current={view === 'settings' ? 'page' : undefined}
        aria-label={t('settings')}
        title={rail ? t('settings') : undefined}
        onclick={() => onview('settings')}
        ><span class="nav-icon"><Icon name="settings" size={20} /></span><span class="nav-label"
          >{t('settings')}</span
        ></button
      >
      <div class="sidebar-controls">
        <button
          class="sidebar-toggle"
          aria-label={ui.sidebarCollapsed ? t('expand') : t('collapse')}
          title={ui.sidebarCollapsed ? t('expand') : t('collapse')}
          aria-expanded={!rail}
          aria-controls="sidebar-navigation"
          onclick={oncollapse}
          ><span class="nav-icon"
            ><Icon name={ui.sidebarCollapsed ? 'expand' : 'collapse'} size={20} /></span
          ><span class="nav-label">{t('collapse')}</span></button
        >
        <button
          class="fullscreen-toggle icon-button"
          aria-label={fullscreen ? t('exitFullscreen') : t('fullscreen')}
          title={fullscreen ? t('exitFullscreen') : t('fullscreen')}
          aria-pressed={fullscreen}
          onclick={() => setFullscreen(!fullscreen)}
          ><Icon name={fullscreen ? 'fullscreen-exit' : 'fullscreen'} size={20} /></button
        >
      </div>
    </div>
  </aside>
  <div class="main-shell">
    <header class="topbar" class:compact>
      <search class="global-search"
        ><Icon name="search" /><input
          onfocus={() => (searching = true)}
          onkeydown={(event) => {
            if (event.key === 'Escape') {
              searching = false;
              search.blur();
            } else if (event.key === 'Enter' && results.length) {
              event.preventDefault();
              results[0].action();
              searching = false;
              search.blur();
            }
          }}
          bind:this={search}
          bind:value={query}
          aria-label={t('search')}
          placeholder={t('search')}
          maxlength="200"
          autocomplete="off"
          spellcheck="false"
        />
        {#if query}<button
            class="icon-button"
            aria-label={t('clear')}
            onclick={() => {
              query = '';
              search.focus();
            }}><Icon name="close" size={16} /></button
          >{/if}
        {#if query.trim() && searching}
          <div class="search-results" role="group" aria-label={t('search')}>
            {#each results as result}<button
                onclick={() => {
                  result.action();
                  searching = false;
                  search.blur();
                }}><Icon name="arrow" size={16} />{result.label}</button
              >{/each}
            {#if !results.length}<p>{t('noResults')}</p>{/if}
          </div>
        {/if}
      </search>
      <div class="topbar-actions">
        <button
          class="host-status"
          class:offline={!ready}
          aria-label={ready ? t('service') : t('offline')}
          title={ready ? t('service') : t('offline')}
          onclick={() => onview('connections')}
          ><Icon name="monitor" size={18} /><span>{ready ? t('service') : t('offline')}</span><span
            class="small-dot"
          ></span></button
        >
        <button
          class="primary-button global-refresh"
          aria-label={t('refresh')}
          title={t('refresh')}
          onclick={onrefresh}><Icon name="refresh" size={18} /><span>{t('refresh')}</span></button
        >
      </div>
    </header>
    <main id="content" tabindex="-1" use:desplazamiento={`vista:${view}`}>
      {@render children()}
    </main>
  </div>
</div>
