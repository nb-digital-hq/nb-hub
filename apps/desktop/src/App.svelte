<!--
 @component
 Coordina vistas y suscripciones del supervisor; conserva la separación de estado por app.
 @props Sin props externas; compone la carcasa a partir de estado nativo y preferencias locales.
-->
<script lang="ts">
  import { recordado, recordar } from './memoria';
  import { onMount, tick } from 'svelte';
  import { residentStatus } from './resident';
  import { listen } from '@tauri-apps/api/event';
  import AppDistribution from './AppDistribution.svelte';
  import Avisos from './Avisos.svelte';
  import { notificar, notificaciones } from './notificaciones.svelte';
  import MeshPanel from './MeshPanel.svelte';
  import InfrastructurePanel from './InfrastructurePanel.svelte';
  import { mergeDistribution, type AppProblem, type JobKind } from './app-operation';
  import MenuSelect from './MenuSelect.svelte';
  import {
    APPS,
    availableFilters,
    isManagedApp,
    appState,
    STATE_LABELS,
    summary,
    type CatalogApp,
    type CatalogId
  } from './catalog';
  import Icon from './Icon.svelte';
  import { localize } from './messages';
  import AppShell from './AppShell.svelte';
  import { translate, type Message } from './i18n';
  import { applyAppearance, readAppearance, type Appearance } from './appearance';
  import { pickNewest } from './resource';
  import * as api from './ipc';
  import type { AppId, Overview, Frequency, DistributionView, UserProfile } from './ipc';
  import { LAYOUTS, readInterface, saveInterface, applyFont, type View } from './interface';
  const initialInterface = readInterface();
  let ui = $state(initialInterface);
  let view = $state<View>(
    location.hash === '#connections'
      ? 'connections'
      : initialInterface.startView === 'last'
        ? initialInterface.lastView
        : initialInterface.startView
  );
  let data = $state<Overview | null>(null);
  let profile = $state<UserProfile | null>(null);
  type LinkedApp = 'nb.sound' | 'nb.books' | 'nb.selfcare';
  const LINKED: readonly LinkedApp[] = ['nb.sound', 'nb.books', 'nb.selfcare'];
  let frequencies = $state<Record<LinkedApp, Frequency | null>>({
    'nb.sound': null,
    'nb.books': null,
    'nb.selfcare': null
  });
  let consentTarget = $state<LinkedApp>('nb.sound');
  let busy = $state<string | null>(null);
  let query = $state('');
  let settingsSection = $state(
    recordado(
      'ajustes.seccion',
      ['general', 'appearance', 'privacy', 'permissions', 'controls', 'about'] as const,
      'general'
    ) as string
  );
  $effect(() => recordar('ajustes.seccion', settingsSection));
  let inventoryEventsReady = $state(false);
  const l = (message: string) => localize(ui.locale, message);
  function greetingFor(name: string): string {
    const hour = new Date().getHours();
    const key =
      hour >= 5 && hour < 12
        ? 'greetingMorning'
        : hour >= 12 && hour < 19
          ? 'greetingAfternoon'
          : 'greetingEvening';
    return t(key).replace('{name}', name);
  }
  $effect(() => {
    void residentStatus(ui.locale)
      .then((status) => {
        if (status.notice) notify(t('quitBusy'), 'error');
      })
      .catch(() => {});
  });
  const t = (key: Message) => translate(ui.locale, key);
  let installedOnly = $state(initialInterface.installedOnly);
  let catalogFilter = $state<'all' | 'installed' | 'detected' | 'installable' | 'upcoming'>(
    recordado(
      'catalogo.filtro',
      ['all', 'installed', 'detected', 'installable', 'upcoming'] as const,
      initialInterface.installedOnly ? 'installed' : 'all'
    )
  );
  let detailsApp = $state<CatalogApp>(APPS[0]);
  let detailsDialog: HTMLDialogElement;
  let consent: HTMLDialogElement;
  let installationDialog: HTMLDialogElement;
  // La distribución es por aplicación: cada una tiene su oferta, su copia
  // administrada y su catálogo. El trabajo en curso es uno solo para todas.
  let distributions = $state<Record<AppId, DistributionView | null>>({
    'nb.sound': null,
    'nb.books': null,
    'nb.selfcare': null
  });
  const appIds: AppId[] = ['nb.sound', 'nb.books', 'nb.selfcare'];
  let problems = $state<Record<AppId, AppProblem | null>>({
    'nb.sound': null,
    'nb.books': null,
    'nb.selfcare': null
  });
  let localJobs = $state<Record<AppId, JobKind | null>>({
    'nb.sound': null,
    'nb.books': null,
    'nb.selfcare': null
  });
  const operationBusy = $derived(
    busy !== null || Object.values(distributions).some((d) => d?.busy)
  );
  const dist = (id: CatalogId) => (isManagedApp(id) ? distributions[id] : null);
  const appName = (id: AppId) =>
    ({ 'nb.sound': 'NB Sound', 'nb.books': 'NB Books', 'nb.selfcare': 'NB SelfCare' })[id];
  let installationAction = $state<'install' | 'uninstall'>('install');
  let installationOffer = $state<DistributionView['offer']>(null);
  let installationApp = $state<AppId>('nb.sound');
  let distributionRead = 0;
  let distributionPolling = false;
  let distributionPending = false;
  const managed = (id: CatalogId) =>
    dist(id)?.installation?.state === 'installed' || dist(id)?.installation?.state === 'corrupt';
  async function refreshDistribution() {
    if (!alive) return;
    if (distributionPolling) {
      distributionPending = true;
      return;
    }
    distributionPolling = true;
    const request = ++distributionRead;
    try {
      const vistas = await Promise.allSettled(appIds.map((id) => api.distributionStatus(id)));
      if (alive && request === distributionRead) {
        for (const [index, result] of vistas.entries()) {
          const id = appIds[index];
          if (result.status === 'fulfilled') {
            distributions[id] = mergeDistribution(distributions[id], result.value);
            if (problems[id]?.source === 'status') problems[id] = null;
          } else {
            const previous = distributions[id];
            if (previous)
              distributions[id] = {
                ...previous,
                busy: false,
                job: null,
                prepared: null,
                package: null
              };
            problems[id] = {
              text: api.explain(result.reason),
              code: typeof result.reason === 'string' ? result.reason : null,
              source: 'status'
            };
          }
        }
      }
    } finally {
      distributionPolling = false;
      if (distributionPending) {
        distributionPending = false;
        void refreshDistribution();
      }
    }
  }
  function requestInstallation(
    action: 'install' | 'uninstall',
    id: AppId = 'nb.sound',
    selected: DistributionView['offer'] = dist(id)?.offer ?? null
  ) {
    if (action === 'install' && !selected) return;
    installationApp = id;
    installationAction = action;
    installationOffer = selected ? { ...selected } : null;
    installationDialog.showModal();
  }
  async function checkUpdates(id: AppId = 'nb.sound') {
    await action(
      'updates',
      async () => {
        localJobs[id] = 'catalog';
        await api.checkSoundUpdates(id);
        notify('Información de actualizaciones comprobada.');
      },
      id
    );
  }
  async function manageInstallation() {
    installationDialog.close();
    const target = installationOffer?.artifactId;
    const id = installationApp;
    await action(
      'package',
      async () => {
        if (installationAction === 'uninstall') {
          localJobs[id] = 'uninstall';
          await api.uninstallSound(id);
          notify('Se quitó la copia administrada. Tus datos se conservan.');
        } else {
          try {
            localJobs[id] = 'prepare';
            await api.prepareSound(target, id);
          } catch (error) {
            if (error === 'PACKAGE_PAUSED') {
              notify('Descarga en pausa. Puedes continuar después.', 'info');
              return;
            }
            throw error;
          }
          localJobs[id] = 'install';
          await api.installSound(target, id);
          notify(t('installedNotice').replace('{app}', appName(id)));
        }
      },
      id
    );
  }
  async function pause(id: AppId) {
    try {
      if (!(await api.pauseSound(id))) notify('La descarga ya terminó.', 'info');
      else notify('Descarga en pausa. Puedes continuar después.', 'info');
      await refreshDistribution();
    } catch (error) {
      problems[id] = {
        text: api.explain(error),
        code: typeof error === 'string' ? error : null,
        source: 'action'
      };
      notify(api.explain(error), 'error');
    }
  }
  async function discard(id: AppId) {
    await action(
      'package',
      async () => {
        localJobs[id] = 'discard';
        await api.discardSoundPackage(
          dist(id)?.prepared?.artifactId ?? dist(id)?.offer?.artifactId,
          id
        );
        notify('Descarga retirada. Puedes descargar una copia nueva.');
      },
      id
    );
  }
  async function resetPreparation(id: AppId) {
    await action(
      'package',
      async () => {
        localJobs[id] = 'discard';
        await api.resetSoundPreparation(id);
        notify('Preparación descartada. Puedes iniciar otra descarga.');
      },
      id
    );
  }
  let settingsModule: Promise<typeof import('./SettingsView.svelte')> | undefined;
  function loadSettings() {
    return (settingsModule ??= import('./SettingsView.svelte').catch((error) => {
      notify(l('No se pudieron cargar los ajustes. Vuelve a intentarlo.'), 'error');
      throw error;
    }));
  }
  let appearance = $state<Appearance>(readAppearance());
  let polling = false;
  let overviewPending = false;
  let cancelling = $state(false);
  let cancellationRequested = false;
  let generation = 0;
  let alive = true;
  const apps = APPS;
  const counters = $derived(summary(data, distributions));
  const filters = $derived(availableFilters(data, distributions));
  const info = (id: CatalogId) => data?.apps.find((app) => app.id === id);
  $effect(() => {
    if (!filters.some((item) => item.id === catalogFilter)) catalogFilter = 'all';
  });
  const visibleApps = $derived(
    apps.filter((app) => {
      const state = appState(app.id, data, dist(app.id));
      const matches =
        catalogFilter === 'all' ||
        (catalogFilter === 'installed' && info(app.id)?.installed) ||
        (catalogFilter === 'detected' && state === 'detected') ||
        state === catalogFilter;
      return (
        matches &&
        `${app.name} ${l(app.category)} ${l(STATE_LABELS[state])}`
          .toLocaleLowerCase(ui.locale)
          .includes(query.toLocaleLowerCase(ui.locale))
      );
    })
  );
  function filterApps(filter: typeof catalogFilter) {
    catalogFilter = filter;
    recordar('catalogo.filtro', filter);
    installedOnly = filter === 'installed';
  }
  async function useDetected(id: AppId) {
    await action(
      'choose',
      async () => {
        await api.useDetectedApp(id, data?.discovery.revision ?? 0);
        notify('Instalación vinculada. Ya puedes abrirla.');
      },
      id
    );
  }
  async function rescan() {
    await api.rescanApplications();
    await refresh();
  }
  async function details(app: CatalogApp) {
    detailsApp = app;
    await tick();
    detailsDialog.showModal();
  }
  function cardOptions(app: CatalogApp) {
    const options: { value: string; label: string; icon?: string; disabled?: boolean }[] = [
      { value: 'details', label: l('Ver detalles'), icon: 'info' }
    ];
    if (isManagedApp(app.id)) {
      if (info(app.id)?.detected && (!info(app.id)?.linked || info(app.id)?.selectionMissing))
        options.push({
          value: 'detected',
          label: l('Usar instalación detectada'),
          icon: 'check',
          disabled: operationBusy
        });
      options.push({
        value: 'choose',
        label: l('Seleccionar ejecutable'),
        icon: 'folder',
        disabled: operationBusy
      });
      if (dist(app.id)?.offer && !managed(app.id))
        options.push({
          value: 'install',
          label: l('Descargar e instalar'),
          icon: 'download',
          disabled: operationBusy
        });
      else if (dist(app.id)?.updateAvailable)
        options.push({
          value: 'install',
          label: l('Actualizar'),
          icon: 'download',
          disabled: operationBusy
        });
      if (dist(app.id)?.metadataSupported)
        options.push({
          value: 'updates',
          label: l('Buscar actualizaciones'),
          icon: 'refresh',
          disabled: operationBusy
        });
      if (managed(app.id))
        options.push({
          value: 'uninstall',
          label: l('Quitar copia administrada'),
          icon: 'close',
          disabled: operationBusy
        });
    }
    return options;
  }
  function cardAction(app: CatalogApp, value: string) {
    if (value === 'details') {
      void details(app);
      return;
    }
    if (!isManagedApp(app.id)) return;
    if (value === 'choose') void choose(app.id);
    else if (value === 'detected') void useDetected(app.id);
    else if (value === 'updates') void checkUpdates(app.id);
    else if (value === 'install' || value === 'uninstall')
      requestInstallation(value === 'install' ? 'install' : 'uninstall', app.id);
  }
  function primaryLabel(app: CatalogApp): string {
    const state = appState(app.id, data, dist(app.id));
    if (state === 'linked' || state === 'managed') return t('open');
    if (state === 'detected' || (state === 'missing' && info(app.id)?.detected))
      return l('Usar instalación');
    if (state === 'installable') return l('Instalar');
    if (state === 'unavailable')
      return dist(app.id)?.metadataSupported ? l('Buscar disponibilidad') : t('unavailable');
    return l(STATE_LABELS[state]);
  }
  function primary(app: CatalogApp) {
    if (!isManagedApp(app.id)) return;
    const state = appState(app.id, data, dist(app.id));
    if (state === 'linked' || state === 'managed') void open(app.id);
    else if (state === 'detected' || (state === 'missing' && info(app.id)?.detected))
      void useDetected(app.id);
    else if (state === 'installable') requestInstallation('install', app.id);
    else if (state === 'unavailable') void checkUpdates(app.id);
  }
  const days = [
    { value: 0, label: 'Nunca' },
    { value: 1, label: 'Cada día' },
    { value: 7, label: 'Cada semana' },
    { value: 30, label: 'Cada mes' }
  ];
  const installed = (id: CatalogId) => data?.apps.find((a) => a.id === id)?.installed ?? false;
  function adopt(target: LinkedApp, next: Frequency) {
    frequencies = { ...frequencies, [target]: pickNewest(frequencies[target], next) };
  }
  function linkFlags(target: LinkedApp) {
    if (target === 'nb.selfcare') {
      return {
        connected: data?.selfcareConnected ?? false,
        authorized: data?.selfcareAuthorized ?? false,
        revoked: data?.selfcareRevoked ?? false
      };
    }
    if (target === 'nb.books') {
      return {
        connected: data?.booksConnected ?? false,
        authorized: data?.booksAuthorized ?? false,
        revoked: data?.booksRevoked ?? false
      };
    }
    return {
      connected: data?.soundConnected ?? false,
      authorized: data?.soundAuthorized ?? false,
      revoked: data?.soundRevoked ?? false
    };
  }
  function openConsent(target: LinkedApp) {
    consentTarget = target;
    consent.showModal();
  }
  async function refresh() {
    if (!alive) return;
    if (polling || busy) {
      overviewPending = true;
      return;
    }
    overviewPending = false;
    const version = generation;
    polling = true;
    try {
      const next = await api.overview();
      if (!alive || version !== generation) return;
      data = next;
      const connectedFlags: Record<LinkedApp, boolean> = {
        'nb.sound': next.soundConnected,
        'nb.books': next.booksConnected,
        'nb.selfcare': next.selfcareConnected
      };
      await Promise.all(
        LINKED.map(async (target) => {
          if (connectedFlags[target]) {
            try {
              const state = await api.readFrequency(target);
              if (alive && version === generation) adopt(target, state);
            } catch {
              if (alive && version === generation) frequencies = { ...frequencies, [target]: null };
            }
          } else {
            frequencies = { ...frequencies, [target]: null };
          }
        })
      );
    } catch (error) {
      if (alive && version === generation) {
        data = null;
        frequencies = { 'nb.sound': null, 'nb.books': null, 'nb.selfcare': null };
        notify(api.explain(error), 'error');
      }
    } finally {
      polling = false;
      if (overviewPending && !busy) void refresh();
    }
  }
  function notify(text: string, variant: 'info' | 'success' | 'error' = 'success') {
    notificar[variant === 'success' ? 'exito' : variant === 'info' ? 'informacion' : 'error'](
      l(text)
    );
  }
  async function action(name: string, task: () => Promise<void>, id?: AppId) {
    if (operationBusy) return;
    busy = name;
    if (id) problems[id] = null;
    try {
      await task();
    } catch (error) {
      if (name === 'connect' && (String(error) === 'CANCELLED' || cancellationRequested))
        notify('Conexión cancelada.');
      else {
        if (id)
          problems[id] = {
            text: api.explain(error),
            code: typeof error === 'string' ? error : null,
            source: 'action'
          };
        notify(api.explain(error), 'error');
      }
    } finally {
      if (id) localJobs[id] = null;
      busy = null;
      await refresh();
      await refreshDistribution();
    }
  }
  async function open(id: AppId) {
    await action(
      id,
      async () => {
        const opened = await api.openApp(id);
        notify(t(opened ? 'openingNotice' : 'alreadyOpenNotice').replace('{app}', appName(id)));
      },
      id
    );
  }
  async function choose(id: AppId) {
    await action(
      'choose',
      async () => {
        if (await api.chooseApp(id)) notify('Aplicación vinculada a este equipo.');
      },
      id
    );
  }
  async function connect() {
    const target = consentTarget;
    consent.close();
    view = 'connections';
    cancellationRequested = false;
    generation++;
    frequencies = { ...frequencies, [target]: null };
    await action('connect', async () => {
      await api.connectApp(target);
      if (cancellationRequested) {
        await api.disconnectApp(target);
        notify('Conexión cancelada.');
        return;
      }
      view = 'connections';
      notify(`${appName(target)} conectado. El ajuste se confirma en tu aplicación.`);
    });
  }
  async function disconnect(target: LinkedApp) {
    generation++;
    frequencies = { ...frequencies, [target]: null };
    await action('disconnect', async () => {
      await api.disconnectApp(target);
      frequencies = { ...frequencies, [target]: null };
      notify(`Enlace desconectado. ${appName(target)} sigue funcionando.`);
    });
  }
  async function cancelConnection() {
    if (cancelling) return;
    cancelling = true;
    cancellationRequested = true;
    try {
      await api.disconnectApp(consentTarget);
    } catch (error) {
      notify(api.explain(error), 'error');
    } finally {
      cancelling = false;
    }
  }
  async function change(target: LinkedApp, value: number) {
    const current = frequencies[target];
    if (!current || busy || value === current.cadaDias) return;
    const revision = current.revision;
    await action('frequency', async () => {
      try {
        const result = await api.changeFrequency(revision, value, target);
        adopt(target, result.frequency);
        notify(
          result.conflict
            ? `El ajuste cambió desde ${appName(target)}. Se muestra su estado actual.`
            : `Frecuencia guardada en ${appName(target)}.`
        );
      } catch (error) {
        try {
          adopt(target, await api.readFrequency(target));
        } catch {
          frequencies = { ...frequencies, [target]: null };
        }
        throw error;
      }
    });
  }
  async function setAppearance(next: Appearance) {
    appearance = next;
    try {
      appearancePersistenceWarning = !applyAppearance(next);
    } catch {
      notify('No se pudo aplicar la apariencia. Inténtalo de nuevo.', 'error');
    }
  }
  let appearancePersistenceWarning = $state(false);
  let interfacePersistenceWarning = $state(false);
  const persistenceWarning = $derived(appearancePersistenceWarning || interfacePersistenceWarning);
  $effect(() => {
    applyFont(ui.font);
    document.documentElement.lang = ui.locale;
    interfacePersistenceWarning = !saveInterface({ ...ui, lastView: view, installedOnly });
  });
  $effect(() => {
    void api.setInterfaceScale(ui.scale).catch(() => {
      notify('No se pudo aplicar la escala de la interfaz.', 'error');
    });
  });
  onMount(() => {
    const navigateFromTray = () => {
      if (location.hash === '#connections') {
        // Un diálogo abierto quedaría encima de la vista nueva: se cierra antes.
        for (const dialog of document.querySelectorAll<HTMLDialogElement>('dialog[open]'))
          dialog.close();
        view = 'connections';
        history.replaceState(null, '', location.pathname);
      }
    };
    navigateFromTray();
    window.addEventListener('hashchange', navigateFromTray);

    const systemTheme = matchMedia('(prefers-color-scheme: dark)');
    const followSystem = () => {
      if (appearance.followSystem) void applyAppearance(appearance, false);
    };
    systemTheme.addEventListener('change', followSystem);
    let unlisten: (() => void) | undefined;
    let unlistenResident: (() => void) | undefined;
    void listen('resident-notice', () => {
      notify(t('quitBusy'), 'error');
    })
      .then((stop) => {
        if (alive) unlistenResident = stop;
        else stop();
      })
      .catch(() => {});
    void listen('applications-changed', () => {
      void refresh();
    })
      .then((stop) => {
        if (alive) {
          unlisten = stop;
          inventoryEventsReady = true;
        } else stop();
      })
      .catch(() => {
        inventoryEventsReady = false;
      });
    void refresh();
    void api
      .userProfile()
      .then((value) => {
        if (alive) profile = value;
      })
      .catch(() => {});
    void refreshDistribution();
    const progressTimer = setInterval(() => {
      if (
        busy === 'package' ||
        busy === 'updates' ||
        Object.values(distributions).some((d) => d?.busy)
      )
        void refreshDistribution();
    }, 1000);
    const waitingSoundTimer = setInterval(() => {
      if (
        !document.hidden &&
        ((data?.soundAuthorized && !data?.soundConnected) ||
          (data?.booksAuthorized && !data?.booksConnected) ||
          (data?.selfcareAuthorized && !data?.selfcareConnected))
      )
        void refresh();
    }, 2500);
    const timer = setInterval(() => {
      if (!document.hidden) {
        void refresh();
      }
    }, 15000);
    for (const target of LINKED) {
      void (async () => {
        while (alive) {
          const connected = linkFlags(target).connected;
          const current = frequencies[target];
          if (connected && current && !document.hidden) {
            const version = generation;
            try {
              const next = await api.observeFrequency(current.revision, target);
              if (alive && version === generation && next) adopt(target, next);
            } catch {
              if (alive && version === generation) frequencies = { ...frequencies, [target]: null };
            }
          } else await new Promise((resolve) => setTimeout(resolve, 400));
        }
      })();
    }
    const visible = () => {
      if (!document.hidden) {
        void refresh();
        void refreshDistribution();
      }
    };
    document.addEventListener('visibilitychange', visible);
    return () => {
      window.removeEventListener('hashchange', navigateFromTray);
      unlisten?.();
      unlistenResident?.();
      systemTheme.removeEventListener('change', followSystem);
      alive = false;
      generation++;
      clearInterval(timer);
      clearInterval(progressTimer);
      clearInterval(waitingSoundTimer);
      notificaciones.vaciar();
      document.removeEventListener('visibilitychange', visible);
    };
  });
</script>

<svelte:window
  onfocus={() => {
    void refresh();
    if (busy !== 'package') void refreshDistribution();
  }}
/>
<AppShell
  {ui}
  {view}
  ready={data?.hostReady ?? false}
  bind:query
  onview={(next) => {
    view = next;
    query = '';
  }}
  onupdates={() => {
    settingsSection = 'about';
    view = 'settings';
  }}
  oncollapse={() => (ui.sidebarCollapsed = !ui.sidebarCollapsed)}
  onrefresh={() => {
    void rescan().catch(() => notify(l('No se pudo actualizar la detección.'), 'error'));
    void refreshDistribution();
  }}
  onerror={() => notify('No se pudo cambiar el modo de pantalla.', 'error')}
>
  {#if view !== 'settings' && view !== 'profile'}
    <div class="page-heading">
      {#if view === 'apps'}
        <div class="hub-greeting">
          <button
            type="button"
            class="profile-avatar"
            aria-label={t('profile')}
            title={t('profile')}
            onclick={() => (view = 'profile')}
          >
            {#if profile?.photoDataUrl}
              <img src={profile.photoDataUrl} alt="" draggable="false" />
            {:else}
              <span>{(profile?.name ?? 'N').slice(0, 1).toUpperCase()}</span>
            {/if}
          </button>
          <div>
            <h1>{profile ? greetingFor(profile.name) : t('apps')}</h1>
            <p>{t('library')}</p>
          </div>
        </div>
      {:else}
        <div>
          <h1>{view === 'resources' ? l('Recursos') : t('connections')}</h1>
          <p>
            {view === 'resources'
              ? l('Modelos, respaldos e infraestructura opcional.')
              : t('service')}
          </p>
        </div>
      {/if}
    </div>
  {/if}
  {#if view === 'apps'}
    <section class="hub-summary" aria-label={l('Resumen de aplicaciones')}>
      <div class="summary-primary">
        <div class="summary-copy">
          <span class="eyebrow">{l('TU SUITE, EN ESTE EQUIPO')}</span>
          <h2>
            {data?.discovery.ready ? counters.installed : '—'}
            <span
              >{l(
                counters.installed === 1 ? 'aplicación encontrada' : 'aplicaciones encontradas'
              )}</span
            >
          </h2>
          <p>{l('De las 6 aplicaciones de la suite.')}</p>
          <div class="summary-counts">
            <span><strong>{counters.detected}</strong> {l('sin vincular')}</span><span
              ><strong>{counters.managed}</strong>
              {l(counters.managed === 1 ? 'administrada' : 'administradas')}</span
            ><span
              ><strong>{counters.installable}</strong>
              {l(counters.installable === 1 ? 'instalable' : 'instalables')}</span
            >
          </div>
          <div class="summary-actions">
            <button class="primary-button" onclick={() => filterApps('installed')}
              ><Icon name="arrow" size={16} />{l('Ver en este equipo')}</button
            >{#if counters.detected > 0}<button
                class="secondary-button"
                onclick={() => filterApps('detected')}>{l('Ver detectadas')}</button
              >{/if}
          </div>
        </div>
        <div class="summary-visual" aria-hidden="true">
          <div class="summary-logos">
            {#each apps.filter((app) => info(app.id)?.installed).slice(0, 4) as app}<img
                src={app.icon}
                alt=""
                draggable="false"
                width="44"
                height="44"
              />{/each}
          </div>
          <span class="summary-number">{counters.installed}<small>/ 6</small></span>
          <div class="suite-progress">
            <span style:width={`${Math.min(counters.installed / 6, 1) * 100}%`}></span>
          </div>
        </div>
      </div>
      <div class="summary-service">
        <span class="eyebrow">{l('SERVICIO LOCAL')}</span>
        <div class="summary-service-status">
          <span class="service-symbol"><Icon name="monitor" size={30} /></span>
          <h2>{data ? (data.hostReady ? t('service') : t('offline')) : l('Comprobando…')}</h2>
        </div>
        <p>
          {LINKED.some((id) => linkFlags(id).connected)
            ? l('Las aplicaciones conectadas comparten funciones autorizadas.')
            : l('Las aplicaciones mantienen sus datos y permisos propios.')}
        </p>
        <div class="discovery-status" role="status">
          <span class="small-dot" class:pending={!data?.discovery.ready}></span>{!data?.discovery
            .ready
            ? l('Buscando aplicaciones…')
            : data.discovery.watching && inventoryEventsReady
              ? l('Detección activa')
              : l('Comprobación periódica')}
        </div>
        {#if data?.discovery.limited}<p class="setting-help">
            {l('Algunas ubicaciones no se pudieron revisar por completo.')}
          </p>{/if}
        <button class="plain-button" onclick={() => (view = 'connections')}
          ><Icon name="arrow" size={16} />{l('Ver conexiones')}</button
        >
      </div>
    </section>
    <div class="library-toolbar">
      <div class="filters" role="group" aria-label={t('apps')}>
        {#each filters as filter}<button
            class:selected={catalogFilter === filter.id}
            aria-pressed={catalogFilter === filter.id}
            data-filter={filter.id}
            onclick={() => filterApps(filter.id)}>{l(filter.label)}</button
          >{/each}
      </div>
      <div class="layout-switcher" role="group" aria-label={l('Vista de aplicaciones')}>
        {#each LAYOUTS as layout}<button
            class:chosen={ui.layout === layout.value}
            aria-label={l(layout.label)}
            title={l(layout.label)}
            aria-pressed={ui.layout === layout.value}
            onclick={() => (ui.layout = layout.value)}><Icon name={layout.icon} /></button
          >{/each}
      </div>
    </div>
    <section
      data-layout={ui.layout}
      class="app-grid"
      aria-label={l('Aplicaciones de NB Digital')}
      aria-busy={!data?.discovery.ready}
    >
      {#each visibleApps as app}
        {@const state = appState(app.id, data, dist(app.id))}
        {@const pendingInstallation =
          !!dist(app.id)?.prepared &&
          !!dist(app.id)?.package &&
          ['absent', 'partial', 'ready'].includes(dist(app.id)!.package!.state)}
        {@const appJob = isManagedApp(app.id) && (!!dist(app.id)?.job || !!localJobs[app.id])}
        <article
          class="app-card"
          class:upcoming={state === 'upcoming'}
          data-app-id={app.id}
          data-app-state={state}
          aria-labelledby={`title-${app.id}`}
        >
          <div class="app-identity">
            <span class="app-icon"><img src={app.icon} alt="" draggable="false" /></span>
            <div>
              <h2 id={`title-${app.id}`}>{app.name}</h2>
              <p>{l(app.category)}</p>
            </div>
            <div class="card-menu">
              <MenuSelect
                variant="actions"
                triggerId={`menu-${app.id}`}
                label={`${l('Opciones de')} ${app.name}`}
                options={cardOptions(app)}
                onchange={(value) => cardAction(app, value)}
              />
            </div>
          </div>
          <span class="installed-label" class:not-installed={!installed(app.id)}
            ><span class="small-dot"></span>{l(STATE_LABELS[state])}</span
          >
          {#if info(app.id)?.version}<small class="managed-note"
              >{l('Versión')} {info(app.id)?.version}</small
            >
          {:else if dist(app.id)?.installation?.state === 'installed'}<small class="managed-note"
              >{l('Versión')} {(dist(app.id)?.installation as { version: string }).version}</small
            >
          {:else if dist(app.id)?.offer && !managed(app.id)}<small class="managed-note"
              >{l('Versión disponible')} {dist(app.id)?.offer?.version}</small
            >
          {:else if state === 'upcoming'}<small class="managed-note"
              >{l('Sin versión de escritorio distribuible.')}</small
            >
          {:else if state === 'missing'}<small class="managed-note"
              >{l('Elige otra copia para volver a usarla.')}</small
            >
          {:else if state === 'detected' && (info(app.id)?.candidateCount ?? 0) > 1}<small
              class="managed-note"
              >{info(app.id)?.candidateCount}
              {l('copias detectadas. La selección manual permite elegir otra.')}</small
            >{/if}
          {#if isManagedApp(app.id)}
            <AppDistribution
              id={app.id}
              status={dist(app.id)}
              problem={problems[app.id]}
              localJob={localJobs[app.id]}
              disabled={operationBusy}
              locale={ui.locale}
              onpause={() => pause(app.id as AppId)}
              oncontinue={() =>
                requestInstallation(
                  'install',
                  app.id as AppId,
                  dist(app.id)?.prepared ?? dist(app.id)?.offer ?? null
                )}
              ondiscard={() => discard(app.id as AppId)}
              onreset={() => resetPreparation(app.id as AppId)}
              oncheck={() => checkUpdates(app.id as AppId)}
              ondismiss={() => {
                problems[app.id as AppId] = null;
              }}
            />
          {/if}
          <div class="card-actions">
            {#if (app.id === 'nb.sound' || app.id === 'nb.books' || app.id === 'nb.selfcare') && (state === 'linked' || state === 'managed')}
              {@const flags = linkFlags(app.id)}
              <button
                class="connect-button plain-button"
                disabled={operationBusy || !data?.hostReady}
                onclick={() =>
                  flags.connected || flags.authorized
                    ? (view = 'connections')
                    : openConsent(app.id)}
                ><Icon name="link" size={18} />{flags.connected || flags.authorized
                  ? l('Gestionar conexión')
                  : l('Conectar')}</button
              >
            {/if}
            {#if state !== 'upcoming' && !pendingInstallation && !appJob}<button
                class="open-button"
                disabled={operationBusy ||
                  state === 'checking' ||
                  state === 'corrupt' ||
                  (state === 'unavailable' && !dist(app.id)?.metadataSupported) ||
                  (state === 'missing' && !info(app.id)?.detected)}
                onclick={() => primary(app)}
                ><Icon
                  name={state === 'installable'
                    ? 'download'
                    : state === 'detected'
                      ? 'check'
                      : state === 'unavailable'
                        ? 'refresh'
                        : 'external'}
                  size={16}
                />{primaryLabel(app)}</button
              >{/if}
          </div>
        </article>
      {/each}
    </section>
    {#if visibleApps.length === 0}<div class="empty-state">
        <Icon name="search" size={30} />
        <p>{l('No hay aplicaciones con estos filtros.')}</p>
        <button
          class="secondary-button"
          onclick={() => {
            query = '';
            filterApps('all');
          }}>{l('Ver todas')}</button
        >
      </div>{/if}
  {:else if view === 'resources'}
    <InfrastructurePanel locale={ui.locale} onnotice={notify} />
  {:else if view === 'connections'}
    <section class="connection-card" aria-labelledby="device-title">
      <div class="connection-title">
        <Icon name="monitor" size={24} />
        <div>
          <h2 id="device-title">{profile?.deviceName ?? l('Este equipo')}</h2>
          <p>
            {data ? t('localOperation') : l('Cargando…')}
          </p>
        </div>
        <span class="connected-pill" class:muted={!data?.hostReady}
          ><span class="small-dot"></span>{data?.hostReady ? t('service') : t('offline')}</span
        >
      </div>
      {#each LINKED as appId}
        {@const flags = linkFlags(appId)}
        {@const frequency = frequencies[appId]}
        {@const name = appName(appId)}
        {@const connecting = busy === 'connect' && consentTarget === appId}
        <div class="connection-row">
          <span class="mini-app {appId.slice(3)}"
            ><img
              src={`/icons/${{ 'nb.sound': 'NB_Sound', 'nb.books': 'NB_Books', 'nb.selfcare': 'NB_SelfCare' }[appId]}.svg`}
              alt=""
              draggable="false"
            /></span
          >
          <div>
            <h3>{name}</h3>
            <p role="status">
              {connecting
                ? l(`Conectando con ${name}`)
                : flags.connected
                  ? l('Conectado')
                  : flags.authorized
                    ? l(`Autorización recordada · Abre ${name} para sincronizar`)
                    : flags.revoked
                      ? l(`Autorización revocada en ${name}`)
                      : l('Sin autorización activa')}
            </p>
            {#if connecting}<small>{l('Si solicita permiso, confírmalo en su ventana.')}</small
              >{/if}
          </div>
          {#if connecting}<button
              class="secondary-button"
              disabled={cancelling}
              onclick={cancelConnection}
              >{cancelling ? l('Cancelando…') : l('Cancelar conexión')}</button
            >{:else if flags.connected}<button
              class="secondary-button"
              disabled={operationBusy || !installed(appId) || !data?.hostReady}
              onclick={() => disconnect(appId)}
              >{busy === 'disconnect' ? l('Desconectando…') : l('Desconectar')}</button
            >{:else if flags.authorized}<div class="connection-actions">
              <button
                class="secondary-button"
                disabled={operationBusy || !installed(appId)}
                onclick={() => open(appId)}
                ><Icon name="external" size={16} />{l(`Abrir ${name}`)}</button
              >
              <button
                class="outline-button"
                disabled={operationBusy}
                onclick={() => disconnect(appId)}
                >{busy === 'disconnect' ? l('Desconectando…') : l('Desconectar')}</button
              >
            </div>{:else}
            <button
              class="secondary-button"
              disabled={operationBusy || !installed(appId) || !data?.hostReady}
              onclick={() => openConsent(appId)}>{l('Conectar')}</button
            >{/if}
        </div>
        {#if flags.connected}<div class="frequency-control">
            <div>
              <strong>{l('Copias automáticas')}</strong>{#if !frequency}<small role="status"
                  >{l(`No se pudo confirmar la frecuencia en ${name}.`)}</small
                >{/if}
            </div>
            <div class="segmented" aria-label={l('Frecuencia de copias')}>
              {#each days as day}<button
                  class:chosen={frequency?.cadaDias === day.value}
                  aria-pressed={frequency?.cadaDias === day.value}
                  disabled={!frequency || operationBusy}
                  onclick={() => change(appId, day.value)}>{l(day.label)}</button
                >{/each}
            </div>
          </div>{/if}
      {/each}
    </section>
    <MeshPanel
      locale={ui.locale}
      {profile}
      onprofile={(next) => (profile = next)}
      onnotice={notify}
    />
  {:else if view === 'profile'}
    <div class="page-heading"><h1>{t('profile')}</h1></div>
    {#await import('./ProfileView.svelte') then module}
      <module.default {ui} {profile} onprofile={(next) => (profile = next)} onnotice={notify} />
    {/await}
  {:else}
    {#await loadSettings()}
      <p role="status">{l('Cargando ajustes…')}</p>
    {:then module}
      <module.default
        bind:section={settingsSection}
        {appearance}
        {ui}
        {persistenceWarning}
        onnotice={notify}
        onappearance={setAppearance}
        oninterface={(next) => (ui = next)}
      />
    {:catch}
      <div class="empty-state">
        <button
          class="secondary-button"
          onclick={() => {
            settingsModule = undefined;
            view = 'apps';
          }}>{l('Ver todas')}</button
        >
      </div>
    {/await}
  {/if}
</AppShell>
<Avisos locale={ui.locale} />
<dialog bind:this={consent} class="modal" aria-labelledby="consent-title">
  <div class="modal-heading">
    <h2 id="consent-title">{l(`Conectar ${appName(consentTarget)}`)}</h2>
    <button class="icon-button" aria-label={t('close')} onclick={() => consent.close()}
      ><Icon name="close" /></button
    >
  </div>
  <p>
    {l(
      `${appName(consentTarget)} compartirá la frecuencia de sus copias de seguridad. Si está cerrado, se abrirá.`
    )}
  </p>
  <ul class="permission-list">
    <li><Icon name="check" size={18} />{l('Consultar la frecuencia')}</li>
    <li><Icon name="check" size={18} />{l('Cambiar entre nunca, diario, semanal y mensual')}</li>
    <li>
      <Icon name="check" size={18} />{l(
        `Recibir los cambios realizados desde ${appName(consentTarget)}`
      )}
    </li>
  </ul>
  <p class="modal-note">
    {l(
      `Requiere una versión compatible de ${appName(consentTarget)}. Si ${appName(consentTarget)} pide confirmación en su ventana, podrá recordar tu autorización. Puedes revocarla allí, en Ajustes → NB Hub. Desconectar mantiene ${appName(consentTarget)} abierto y conserva los permisos recordados.`
    )}
  </p>
  <div class="modal-actions">
    <button class="plain-button" onclick={() => consent.close()}>{l('Cancelar')}</button><button
      class="primary-button"
      onclick={connect}>{l('Conectar')}</button
    >
  </div>
</dialog>

<dialog
  class="modal distribution-modal"
  bind:this={installationDialog}
  aria-labelledby="installation-title"
>
  <h2 id="installation-title">
    {installationAction === 'uninstall'
      ? t('removeTitle').replace('{app}', appName(installationApp))
      : dist(installationApp)?.updateAvailable
        ? t('updateTitle').replace('{app}', appName(installationApp))
        : t('installTitle').replace('{app}', appName(installationApp))}
  </h2>
  <p>
    {installationAction === 'uninstall'
      ? t('removeHelp')
      : t('installHelp')
          .replace('{app}', appName(installationApp))
          .replace('{version}', installationOffer?.version ?? '')}
  </p>
  {#if installationAction !== 'uninstall' && installationOffer}
    <p class="modal-note">
      {l('Tamaño de descarga:')}
      {(installationOffer.bytes / 1_000_000).toLocaleString(ui.locale, {
        maximumFractionDigits: 1
      })} MB.
    </p>
  {/if}
  <p class="modal-note">
    {l('Cierra')}
    {appName(installationApp)}
    {l('antes de continuar. Tus datos permanecen bajo el control de')}
    {appName(installationApp)}.
  </p>
  <div class="package-actions">
    <button class="plain-button" onclick={() => installationDialog.close()}>{l('Cancelar')}</button>
    <button class="primary-button" disabled={operationBusy} onclick={manageInstallation}
      >{installationAction === 'uninstall' ? t('removeCopy') : l('Descargar e instalar')}</button
    >
  </div>
</dialog>

<dialog bind:this={detailsDialog} class="modal app-details" aria-labelledby="app-details-title">
  <div class="modal-heading">
    <img src={detailsApp.icon} alt="" draggable="false" width="56" height="56" />
    <h2 id="app-details-title">{detailsApp.name}</h2>
    <button class="icon-button" aria-label={t('close')} onclick={() => detailsDialog.close()}
      ><Icon name="close" /></button
    >
  </div>
  <p>{l(detailsApp.category)}</p>
  <p class="detail-status">{l(STATE_LABELS[appState(detailsApp.id, data, dist(detailsApp.id))])}</p>
  {#if appState(detailsApp.id, data, dist(detailsApp.id)) === 'upcoming'}<p class="setting-help">
      {l(
        'Sin versión de escritorio distribuible. No se ofrecen descargas ni funciones anticipadas.'
      )}
    </p>{:else}<p class="setting-help">
      {l('Copias detectadas')}: {info(detailsApp.id)?.candidateCount ?? 0}
    </p>
    <p class="setting-help">
      {l(
        'Usar una instalación no autoriza el acceso a sus datos. Cada aplicación solicita sus permisos por separado.'
      )}
    </p>{/if}
  <div class="modal-actions">
    <button class="primary-button" onclick={() => detailsDialog.close()}>{t('close')}</button>
  </div>
</dialog>
