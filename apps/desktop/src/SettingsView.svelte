<!--
 @component
 Ajustes de página con índice propio independiente del colapso del lateral.
 @props section selecciona la categoría; appearance/ui son preferencias; persistenceWarning indica fallo real; onappearance/oninterface aplican cambios; onnotice comunica avisos operativos.
-->
<script lang="ts">
  import { desplazamiento, recordado, recordar } from './memoria';
  import { onMount, tick } from 'svelte';
  import { residentStatus, quitHub, type ResidentStatus } from './resident';
  import MeshFirewall from './MeshFirewall.svelte';
  import Icon from './Icon.svelte';
  import Logo from './Logo.svelte';
  import fontLicenses from '../public/fuentes/LICENCIAS.md?raw';
  import thirdParty from '../../../THIRD-PARTY-NOTICES.md?raw';
  import { localize } from './messages';
  import * as api from './ipc';
  import { GROUPS, THEMES, type Appearance } from './appearance';
  import { FONTS, LAYOUTS, SCALES, type InterfacePreferences } from './interface';
  import { translate, type Message } from './i18n';
  import MenuSelect from './MenuSelect.svelte';
  import UpdatePanel from './UpdatePanel.svelte';
  let {
    section = $bindable('general'),
    appearance,
    ui,
    persistenceWarning,
    onappearance,
    oninterface,
    onnotice
  }: {
    section?: string;
    appearance: Appearance;
    ui: InterfacePreferences;
    persistenceWarning: boolean;
    onappearance: (next: Appearance) => void;
    oninterface: (next: InterfacePreferences) => void;
    onnotice: (text: string, variant: 'info' | 'success' | 'error') => void;
  } = $props();
  let group = $state<string>(
    recordado<string>('ajustes.grupo', ['all', ...GROUPS.map(([id]) => id)], 'all')
  );
  let legalDialog = $state<'fonts' | 'thirdParty' | null>(null);
  let legalModal: HTMLDialogElement;
  let legalText: HTMLPreElement | undefined = $state();
  function openLegal(kind: 'fonts' | 'thirdParty') {
    legalDialog = kind;
    void tick().then(() => {
      if (legalText) legalText.scrollTop = 0;
      legalModal?.showModal();
      if (legalText) legalText.scrollTop = 0;
    });
  }
  function formatLegal(raw: string): string {
    return raw
      .split(/\r?\n/)
      .filter((line) => !/^\s*\|(?:\s*[-:]+\s*\|)+\s*$/.test(line))
      .map((line) => {
        const cleaned = line
          .replace(/^#{1,6}\s+/, '')
          .replace(/\*\*(.*?)\*\*/g, '$1')
          .replace(/`([^`]+)`/g, '$1');
        if (/^\s*\|.*\|\s*$/.test(cleaned)) {
          return cleaned
            .split('|')
            .slice(1, -1)
            .map((cell) => cell.trim())
            .filter(Boolean)
            .join(' — ');
        }
        return cleaned;
      })
      .join('\n')
      .trim();
  }
  const t = (key: Message) => translate(ui.locale, key);
  const sections = [
    { id: 'general', key: 'general', icon: 'settings' },
    { id: 'appearance', key: 'appearance', icon: 'sun' },
    { id: 'privacy', key: 'privacy', icon: 'shield' },
    { id: 'permissions', key: 'permissions', icon: 'shield' },
    { id: 'controls', key: 'controls', icon: 'keyboard' },
    { id: 'about', key: 'about', icon: 'info' }
  ] as const;
  let resident = $state<ResidentStatus | null>(null);
  let quitting = $state(false);
  onMount(() => {
    let active = true;
    const refresh = () =>
      residentStatus(ui.locale)
        .then((status) => {
          if (active) {
            resident = status;
            if (status.notice) onnotice(t('quitBusy'), 'error');
          }
        })
        .catch(() => {});
    void refresh();
    const timer = setInterval(refresh, 15000);
    return () => {
      active = false;
      clearInterval(timer);
    };
  });
  function setKeepInTray(keep: boolean) {
    residentStatus(ui.locale, keep)
      .then((status) => (resident = status))
      .catch(() => onnotice(t('quitBusy'), 'error'));
  }
  let version = $state('');
  onMount(() => {
    api
      .hubUpdateStatus()
      .then((status) => (version = status.currentVersion))
      .catch(() => {});
  });
  async function quit() {
    quitting = true;
    try {
      await quitHub();
    } catch {
      onnotice(t('quitBusy'), 'error');
      quitting = false;
    }
  }
  const fonts = FONTS.map((name) => ({
    id: name,
    // Se muestra el nombre de la familia sin el de la empresa que la publica.
    name: name.replace(/^IBM /, ''),
    family: `'${name}', sans-serif`
  }));
  let scaleGroup = $state<HTMLDivElement>();
  async function changeScale(scale: number) {
    oninterface({ ...ui, scale });
    await tick();
    // La escala nativa se aplica en el siguiente fotograma: centrar después.
    requestAnimationFrame(() =>
      requestAnimationFrame(() => scaleGroup?.scrollIntoView({ block: 'center' }))
    );
  }
  const styles = [
    { id: 'material', labelKey: 'styleMaterial', descKey: 'styleMaterialDesc' },
    { id: 'cupertino', labelKey: 'styleCupertino', descKey: 'styleCupertinoDesc' },
    { id: 'fluent', labelKey: 'styleFluent', descKey: 'styleFluentDesc' }
  ] as const;
  const groups = $derived([
    { value: 'all', label: `${t('all')} · ${THEMES.length}` },
    ...GROUPS.map(([value, name]) => ({
      value,
      label: `${name === 'personal' ? t('personal') : name} · ${THEMES.filter((theme) => theme.grupo === value).length}`
    }))
  ]);
</script>

<div class="settings-layout">
  <nav class="settings-navigation" aria-label={t('settings')}>
    {#each sections as item}<button
        class:active={section === item.id}
        aria-current={section === item.id ? 'page' : undefined}
        onclick={() => (section = item.id)}
        ><Icon name={item.icon} size={18} /><span>{t(item.key)}</span></button
      >{/each}
  </nav>
  <div class="settings-content" use:desplazamiento={`ajustes:${section}`}>
    <!-- El índice ya dice dónde se está: el título solo lo leen los lectores de
         pantalla, y el contenido sube para ganar espacio. -->
    <h1 class="solo-lectores">{t('settings')}</h1>
    {#if persistenceWarning}<p class="error-banner" role="alert">{t('storage')}</p>{/if}
    {#if section === 'general'}
      <section class="settings-section" aria-labelledby="general-title">
        <div class="section-heading"><h2 id="general-title">{t('general')}</h2></div>
        <div class="setting-row">
          <strong>{t('startView')}</strong><MenuSelect
            label={t('startView')}
            value={ui.startView}
            options={['last', 'apps', 'connections', 'resources', 'settings'].map((value) => ({
              value,
              label: t(value === 'last' ? 'lastView' : (value as Message))
            }))}
            onchange={(startView) =>
              oninterface({ ...ui, startView: startView as InterfacePreferences['startView'] })}
          />
        </div>
        <div class="setting-row">
          <strong>{t('layout')}</strong>
          <div class="layout-switcher" role="radiogroup" aria-label={t('layout')}>
            {#each LAYOUTS as item}<button
                type="button"
                role="radio"
                aria-checked={ui.layout === item.value}
                class:chosen={ui.layout === item.value}
                aria-label={localize(ui.locale, item.label)}
                title={localize(ui.locale, item.label)}
                onclick={() => oninterface({ ...ui, layout: item.value })}
                ><Icon name={item.icon} size={18} /></button
              >{/each}
          </div>
        </div>
        <label class="contrast-setting ajuste interruptor"
          ><span><strong>{t('compact')}</strong></span><input
            type="checkbox"
            role="switch"
            checked={ui.sidebarCollapsed}
            onchange={(event) =>
              oninterface({ ...ui, sidebarCollapsed: event.currentTarget.checked })}
          /><span class="switch-track" aria-hidden="true"></span></label
        >
      </section>
      <section class="settings-section" aria-labelledby="lifecycle-title">
        <div class="section-heading"><h2 id="lifecycle-title">{t('lifecycle')}</h2></div>
        <div class="setting-row">
          <strong
            >{resident?.hostReady ? t('service') : resident ? t('offline') : t('checking')}</strong
          ><span class="lifecycle-tray"
            >{resident?.trayAvailable
              ? t('trayActive')
              : resident
                ? t('trayMissing')
                : t('checking')}</span
          >
        </div>
        <label class="contrast-setting ajuste interruptor"
          ><span><strong>{t('keepTray')}</strong></span><input
            type="checkbox"
            role="switch"
            checked={resident?.keepInTray ?? true}
            disabled={!resident}
            onchange={(event) => setKeepInTray(event.currentTarget.checked)}
          /><span class="switch-track" aria-hidden="true"></span></label
        >
        <p class="setting-help">
          {!resident
            ? t('checking')
            : !resident.keepInTray
              ? t('closeQuitChosen')
              : resident.trayAvailable
                ? t('closeResident')
                : t('closeExit')}
        </p>
        <p class="setting-help">{t('quitHelp')}</p>
        <div class="section-actions">
          <button class="outline-button" disabled={quitting} onclick={quit}
            ><Icon name="close" size={18} />{t('quitHub')}</button
          >
        </div>
      </section>
    {:else if section === 'controls'}
      <section class="settings-section" aria-labelledby="controls-title">
        <div class="section-heading"><h2 id="controls-title">{t('controls')}</h2></div>
        <p class="setting-help">{t('controlsHelp')}</p>
        <dl class="atajos">
          <div>
            <dt><kbd>Ctrl+K / Meta+K</kbd></dt>
            <dd>{t('focusSearch')}</dd>
          </div>
          <div>
            <dt><kbd>F11</kbd></dt>
            <dd>{t('fullscreen')}</dd>
          </div>
          <div>
            <dt><kbd>Escape</kbd></dt>
            <dd>{t('escapeFullscreen')}</dd>
          </div>
        </dl>
      </section>
    {:else if section === 'appearance'}
      <section class="settings-section" aria-labelledby="appearance-title">
        <div class="section-heading"><h2 id="appearance-title">{t('appearance')}</h2></div>
        <div class="setting-row ajuste">
          <span class="rotulo"
            ><strong>{t('language')}</strong><small>{t('languageHelp')}</small></span
          >
          <div class="segmented escalas" role="radiogroup" aria-label={t('language')}>
            {#each [{ value: 'es', label: 'Español' }, { value: 'en', label: 'English' }, { value: 'pt', label: 'Português' }] as lang}<button
                lang={lang.value}
                role="radio"
                aria-checked={ui.locale === lang.value}
                class:chosen={ui.locale === lang.value}
                onclick={() =>
                  oninterface({ ...ui, locale: lang.value as InterfacePreferences['locale'] })}
                >{lang.label}</button
              >{/each}
          </div>
        </div>
        <h3 class="style-heading">{t('designStyle')}</h3>
        <div class="style-options" role="radiogroup" aria-label={t('designStyle')}>
          {#each styles as style}<button
              class="style-option"
              class:selected={appearance.designStyle === style.id}
              role="radio"
              aria-checked={appearance.designStyle === style.id}
              data-design-style={style.id}
              onclick={() => onappearance({ ...appearance, designStyle: style.id })}
              ><span class="muestra-lenguaje" data-estilo={style.id} aria-hidden="true"
                ><i></i><span><i></i><i></i></span></span
              ><span class="style-option-copy"
                ><strong>{t(style.labelKey)}</strong><small>{t(style.descKey)}</small></span
              ></button
            >{/each}
        </div>
        <label class="contrast-setting ajuste interruptor"
          ><span><strong>{t('system')}</strong><small>{t('systemHelp')}</small></span><input
            type="checkbox"
            role="switch"
            checked={appearance.followSystem}
            onchange={(event) =>
              onappearance({ ...appearance, followSystem: event.currentTarget.checked })}
          /><span class="switch-track" aria-hidden="true"></span></label
        >
        <div class="theme-heading">
          <h3>{t('themes')}</h3>
          <MenuSelect
            label={t('themes')}
            options={groups}
            value={group}
            onchange={(value) => {
              group = value;
              recordar('ajustes.grupo', value);
            }}
          />
        </div>
        <div class="theme-catalog" use:desplazamiento={`temas:${group}`}>
          {#each GROUPS.filter(([id]) => group === 'all' || group === id) as [id, name]}
            <fieldset class="theme-group">
              <legend>{name === 'personal' ? t('personal') : name}</legend>
              <div class="theme-options temas">
                {#each THEMES.filter((theme) => theme.grupo === id) as theme}
                  <button
                    class="theme-option"
                    class:selected={!appearance.followSystem && appearance.themeId === theme.id}
                    aria-pressed={!appearance.followSystem && appearance.themeId === theme.id}
                    data-theme-id={theme.id}
                    title={localize(ui.locale, theme.nombre)}
                    onclick={() =>
                      onappearance({ ...appearance, themeId: theme.id, followSystem: false })}
                  >
                    <span
                      class="maqueta-tema"
                      style={`--fondo:${theme.colores.fondo};--superficie:${theme.colores.superficie};--elevado:${theme.colores.fondoElevado};--acento:${theme.colores.acento}`}
                      aria-hidden="true"
                      ><span class="maqueta-lateral"></span><span class="maqueta-principal"
                        ><span class="maqueta-cabecera"></span><span class="maqueta-cuerpo"
                          ><span class="maqueta-tarjeta"></span><span class="maqueta-boton"
                          ></span></span
                        ></span
                      ></span
                    >
                    <span class="theme-caption"
                      ><span>{localize(ui.locale, theme.nombre)}</span></span
                    >
                  </button>
                {/each}
              </div>
            </fieldset>
          {/each}
        </div>
        <h3 class="font-heading" id="display-title">{t('type')}</h3>
        <p class="setting-help">{t('localFonts')}</p>
        <div class="font-options tipografias" role="radiogroup" aria-label={t('type')}>
          {#each fonts as font}<button
              class="font-option"
              class:selected={ui.font === font.id}
              role="radio"
              aria-checked={ui.font === font.id}
              data-font={font.id}
              style:font-family={font.family}
              onclick={() => oninterface({ ...ui, font: font.id })}
              ><strong>{font.name}</strong><span>{t('sample')}</span></button
            >{/each}
        </div>
        <div class="setting-row ajuste">
          <span class="rotulo"><strong>{t('size')}</strong></span>
          <div
            bind:this={scaleGroup}
            class="scale-control segmented escalas"
            role="radiogroup"
            aria-label={t('size')}
          >
            {#each SCALES as scale}<button
                data-scale={scale}
                class:chosen={ui.scale === scale}
                role="radio"
                aria-checked={ui.scale === scale}
                onclick={() => changeScale(scale)}>{scale} %</button
              >{/each}
          </div>
        </div>
        <div class="section-actions">
          <button
            class="outline-button reset-display"
            onclick={() => oninterface({ ...ui, scale: 100, font: 'IBM Plex Sans' })}
            >{t('reset')}</button
          >
        </div>
        {#each [{ key: 'contrast', help: 'contrastHelp', prop: 'highContrast' }, { key: 'motion', help: 'motionHelp', prop: 'reducedMotion' }] as option}
          <label class="contrast-setting ajuste interruptor"
            ><span
              ><strong>{t(option.key as Message)}</strong><small>{t(option.help as Message)}</small
              ></span
            ><input
              type="checkbox"
              role="switch"
              aria-label={t(option.key as Message)}
              checked={appearance[option.prop as 'highContrast' | 'reducedMotion']}
              onchange={(event) =>
                onappearance({ ...appearance, [option.prop]: event.currentTarget.checked })}
            /><span class="switch-track" aria-hidden="true"></span></label
          >
        {/each}
      </section>
    {:else if section === 'permissions'}
      <h2>{t('permissions')}</h2>
      <MeshFirewall locale={ui.locale} />
    {:else if section === 'privacy'}
      <section class="settings-section">
        <h2>{t('localOperation')}</h2>
        <p class="setting-help">{t('localOperationHelp')}</p>
      </section>
      <section class="settings-section">
        <h2>{t('isolation')}</h2>
        <p class="setting-help">{t('isolationHelp')}</p>
      </section>
      <section class="settings-section">
        <h2>{t('networkLimits')}</h2>
        <p class="setting-help">{t('networkLimitsHelp')}</p>
      </section>
    {:else}<section class="settings-section about-section">
        <div class="section-heading"><h2>{t('about')}</h2></div>
        <div class="marca">
          <Logo />
          <div>
            <strong>NB Hub</strong>
            {#if version}<span>{version}</span>{/if}
          </div>
        </div>
        <p class="setting-help">{t('aboutSummary')}</p>
        <p class="setting-help">{t('license')}: Apache 2.0. {t('aboutFonts')}</p>
        <p class="setting-help">{t('aboutThirdParty')}</p>
        <div class="section-actions">
          <button type="button" class="outline-button" onclick={() => openLegal('fonts')}
            >{t('viewFontLicenses')}</button
          >
          <button type="button" class="outline-button" onclick={() => openLegal('thirdParty')}
            >{t('viewThirdParty')}</button
          >
        </div>
      </section>
      <!-- Como en el resto de la suite, las actualizaciones viven dentro de «Acerca de». -->
      <UpdatePanel locale={ui.locale} {onnotice} />{/if}
  </div>
</div>
<dialog
  bind:this={legalModal}
  class="modal legal-dialog"
  aria-labelledby="legal-dialog-title"
  onclose={() => {
    if (legalText) legalText.scrollTop = 0;
    legalDialog = null;
  }}
>
  <div class="modal-heading">
    <h2 id="legal-dialog-title">
      {legalDialog === 'fonts' ? t('fontLicenses') : t('licenseNotices')}
    </h2>
    <button class="icon-button" aria-label={t('close')} onclick={() => legalModal.close()}
      ><Icon name="close" /></button
    >
  </div>
  {#key legalDialog}
    <pre bind:this={legalText} class="license-text" data-menu-nativo="true">{legalDialog === 'fonts'
        ? formatLegal(fontLicenses)
        : formatLegal(thirdParty)}</pre>
  {/key}
  <div class="modal-actions">
    <button class="primary-button" onclick={() => legalModal.close()}>{t('close')}</button>
  </div>
</dialog>
