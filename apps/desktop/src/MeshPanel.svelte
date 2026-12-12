<!--
 @component
 Vinculación Mesh real con invitación temporal, comparación bilateral y revocación persistente.
 @props locale selecciona idioma; onnotice entrega avisos al toast común.
-->
<script lang="ts">
  import { onMount } from 'svelte';
  import MeshFirewall from './MeshFirewall.svelte';
  import Icon from './Icon.svelte';
  import CopyValue from './CopyValue.svelte';
  import MenuSelect from './MenuSelect.svelte';
  import { localize } from './messages';
  import * as api from './ipc';
  import type { UserProfile } from './ipc';
  import {
    meshCommand,
    meshError,
    presenceScope,
    PUERTO_MESH,
    type MeshCommand,
    type MeshStatus,
    type MeshInvitation,
    type MeshPending
  } from './mesh';
  import type { Locale } from './i18n';
  let {
    locale,
    profile = null,
    onprofile,
    onnotice
  }: {
    locale: Locale;
    profile?: UserProfile | null;
    onprofile?: (next: UserProfile) => void;
    onnotice: (text: string, variant: 'info' | 'success' | 'error') => void;
  } = $props();
  const uid = $props.id();
  const l = (s: string) => localize(locale, s);
  let firewallRevision = $state(0);
  let loadFailed = $state(false);
  let status = $state<MeshStatus | null>(null),
    busy = $state(false),
    joining = $state(false);
  let ip = $state(''),
    label = $state(''),
    labelEdited = $state(false),
    discovery = $state(true),
    manual = $state('');
  let invitation = $state<MeshInvitation | null>(null),
    now = $state(Date.now());
  let matched = $state<Record<string, boolean>>({}),
    permission = $state<Record<string, boolean>>({});
  let addresses = $state<Record<string, string>>({});
  let revokeId = $state<string | null>(null);
  let pairDialog: HTMLDialogElement,
    revokeDialog: HTMLDialogElement,
    manualDialog: HTMLDialogElement;
  let alive = true,
    polling = false,
    generation = 0,
    lastNotice: string | null = null;
  $effect(() => {
    if (!labelEdited && profile?.deviceName) label = profile.deviceName;
  });
  async function saveDeviceLabel() {
    const clean = label.trim();
    if (!clean || clean === profile?.deviceName) {
      labelEdited = false;
      return;
    }
    try {
      const next = await api.setDeviceName(clean);
      onprofile?.(next);
      label = next.deviceName;
      labelEdited = false;
      onnotice(l('Nombre del equipo guardado.'), 'success');
    } catch {
      onnotice(l('No se pudo actualizar el perfil.'), 'error');
    }
  }
  async function restoreDeviceLabel() {
    try {
      const next = await api.restoreDeviceName();
      onprofile?.(next);
      label = next.deviceName;
      labelEdited = false;
      onnotice(l('Nombre del equipo restaurado al del sistema.'), 'success');
    } catch {
      onnotice(l('No se pudo restaurar el nombre.'), 'error');
    }
  }
  const unknownDiscovered = $derived(
    (status?.discovered ?? []).filter(
      (found) => !status?.peers.some((peer) => peer.id === found.id)
    )
  );
  const seconds = $derived(
    Math.max(0, Math.ceil(((invitation?.expires_at ?? 0) * 1000 - now) / 1000))
  );
  const addressOptions = $derived(
    (status?.interfaces ?? []).map((value) => ({
      value,
      label: `${value === '127.0.0.1' ? l('Solo este equipo') : l('Red local')} · ${value}`
    }))
  );
  async function refresh() {
    if (!alive || polling || busy) return;
    polling = true;
    const version = generation;
    try {
      const reply = await meshCommand({ op: 'status' });
      if (!alive || version !== generation || reply.type !== 'status') return;
      loadFailed = false;
      const previous = status;
      status = reply;
      if (!ip) ip = reply.interfaces.find((ip) => ip !== '127.0.0.1') ?? '127.0.0.1';
      if (reply.pending.length || reply.notice) joining = false;
      if (reply.notice && reply.notice !== lastNotice)
        onnotice(l(meshError(reply.notice)), reply.notice === 'MESH_REJECTED' ? 'info' : 'error');
      lastNotice = reply.notice;
      if (
        previous &&
        reply.peers.some(
          (p) => p.online && !previous.peers.some((old) => old.id === p.id && old.online)
        )
      ) {
        if (pairDialog?.open) {
          pairDialog.close();
          invitation = null;
        }
        onnotice(l('Dispositivo conectado y verificado.'), 'success');
        joining = false;
      }
    } catch (error) {
      if (alive && version === generation) {
        loadFailed = true;
        status = null;
        onnotice(l(meshError(error)), 'error');
      }
    } finally {
      polling = false;
    }
  }
  async function run(command: MeshCommand, success?: string) {
    if (busy) return;
    busy = true;
    generation++;
    if (command.op === 'join' || command.op === 'reconnect') lastNotice = null;
    try {
      const reply = await meshCommand(command);
      if (reply.type === 'status') status = reply;
      if (success) onnotice(l(success), 'success');
      return reply;
    } catch (error) {
      joining = false;
      if (pairDialog?.open) {
        pairDialog.close();
        invitation = null;
      }
      onnotice(l(meshError(error)), 'error');
    } finally {
      busy = false;
      void refresh();
    }
  }
  async function start() {
    await saveDeviceLabel();
    await run(
      {
        op: 'start',
        listen_ip: ip,
        port: PUERTO_MESH,
        label: label.trim() || (profile?.deviceName ?? ''),
        discovery,
        ephemeral: false
      },
      'NB Mesh activado.'
    );
    firewallRevision++;
  }
  async function stop() {
    await run({ op: 'stop' }, 'NB Mesh desactivado.');
    invitation = null;
    joining = false;
  }
  async function createInvitation() {
    firewallRevision++;
    const reply = await run({ op: 'create_invitation', ttl_seconds: 120 });
    if (reply?.type === 'invitation') {
      invitation = reply;
      now = Date.now();
      if (!pairDialog.open) pairDialog.showModal();
    }
  }
  async function cancelInvitation() {
    if (invitation && status?.pending[0]) {
      const p = status.pending[0];
      await run({ op: 'confirm', pair_id: p.id, code: p.code, accept: false, scopes: [] });
    }
    const reply = await run({ op: 'cancel_invitation' });
    if (reply) {
      pairDialog.close();
      invitation = null;
    }
  }
  async function join() {
    joining = true;
    const result = await run({ op: 'join', uri: manual.trim() }, 'Esperando al otro dispositivo.');
    if (result) manualDialog?.close();
    else joining = false;
  }
  async function confirm(p: MeshPending, accept: boolean) {
    await run(
      {
        op: 'confirm',
        pair_id: p.id,
        code: p.code,
        accept,
        scopes: permission[p.id] === false ? [] : [presenceScope]
      },
      accept ? 'Confirmación enviada.' : 'Vinculación rechazada.'
    );
    if (!accept && pairDialog.open) {
      pairDialog.close();
      invitation = null;
    }
  }
  async function revoke() {
    const id = revokeId;
    revokeDialog.close();
    if (id)
      await run({ op: 'revoke', peer_id: id }, 'Dispositivo revocado. Sus conexiones se cerraron.');
    revokeId = null;
  }
  // El anuncio sin nombre llega como «NB»: se muestra traducido.
  const etiqueta = (label: string) => (label === 'NB' ? l('Dispositivo detectado') : label);
  onMount(() => {
    alive = true;
    void refresh();
    let tick = 0;
    const timer = setInterval(() => {
      now = Date.now();
      if (!document.hidden && (status?.active || ++tick % 5 === 0)) void refresh();
    }, 1000);
    return () => {
      alive = false;
      generation++;
      clearInterval(timer);
    };
  });
  const activity = (time: number | null) =>
    time
      ? new Intl.DateTimeFormat(locale, { dateStyle: 'short', timeStyle: 'short' }).format(
          time * 1000
        )
      : l('Sin actividad confirmada');
</script>

{#snippet pendingControls(p: MeshPending)}
  <div class="mesh-verification">
    <p>{l('Compara este código en ambos dispositivos.')}</p>
    <strong class="mesh-sas">{p.code.slice(0, 3)} {p.code.slice(3)}</strong>
    {#if p.approved}<p role="status">{l('Esperando la confirmación del otro dispositivo.')}</p>
      <button class="plain-button" disabled={busy} onclick={() => confirm(p, false)}
        >{l('Cancelar vínculo')}</button
      >
    {:else}
      <div class="mesh-check">
        <input
          type="checkbox"
          aria-labelledby={`${uid}-match-${p.id}`}
          checked={matched[p.id] === true}
          onchange={(e) => (matched[p.id] = e.currentTarget.checked)}
        /><span id={`${uid}-match-${p.id}`}>{l('El código coincide en ambos dispositivos.')}</span>
      </div>
      <div class="mesh-check">
        <input
          type="checkbox"
          aria-labelledby={`${uid}-perm-${p.id}`}
          checked={permission[p.id] !== false}
          onchange={(e) => (permission[p.id] = e.currentTarget.checked)}
        /><span id={`${uid}-perm-${p.id}`}>{l('Autorizar el estado de conexión en NB Hub')}</span>
      </div>
      <div class="mesh-actions">
        <button class="plain-button" disabled={busy} onclick={() => confirm(p, false)}
          >{l('Rechazar')}</button
        ><button
          class="primary-button"
          disabled={busy || !matched[p.id]}
          onclick={() => confirm(p, true)}>{l('Confirmar vínculo')}</button
        >
      </div>
    {/if}
  </div>
{/snippet}
<section class="connection-card mesh-card" aria-labelledby="mesh-title" aria-busy={busy}>
  <div class="connection-title">
    <Icon name="link" size={24} />
    <div>
      <h2 id="mesh-title">NB Mesh</h2>
      <p>{l('Vincula dispositivos en tu red local.')}</p>
    </div>
    <span class="connected-pill" class:muted={!status?.active}
      >{l(status?.active ? 'Activo' : status ? 'Desactivado' : 'Comprobando…')}</span
    >
  </div>
  <MeshFirewall {locale} aviso revision={`${status?.listenAddress ?? ''}:${firewallRevision}`} />
  {#if !status}
    <div class="empty-state">
      <Icon name="device" size={28} />
      <p>{l(loadFailed ? 'No se pudo consultar el estado de Mesh.' : 'Comprobando…')}</p>
      <button class="secondary-button" onclick={refresh}>{l('Volver a comprobar')}</button>
    </div>
  {:else if !status.active}
    <div class="mesh-setup">
      <p>
        {l(
          'Activa Mesh para vincular dispositivos. Las aplicaciones mantienen su funcionamiento offline.'
        )}
      </p>
      <div class="mesh-device-name">
        <label
          >{l('Nombre de este equipo')}
          <div class="mesh-name-row">
            <input
              bind:value={label}
              maxlength="80"
              autocomplete="off"
              oninput={() => (labelEdited = true)}
              onchange={saveDeviceLabel}
            />{#if profile?.isCustomDeviceName || (profile?.osDeviceName && label.trim() !== profile.osDeviceName)}
              <button type="button" class="outline-button" onclick={restoreDeviceLabel}
                >{l('Restaurar nombre')}</button
              >
            {/if}
          </div></label
        >
      </div>
      <div class="mesh-interface">
        <span>{l('Conectar desde')}</span><MenuSelect
          label={l('Conectar desde')}
          options={addressOptions}
          value={ip}
          onchange={(value) => (ip = value)}
        />
      </div>
      <div class="mesh-check">
        <input type="checkbox" aria-labelledby={`${uid}-discovery`} bind:checked={discovery} /><span
          id={`${uid}-discovery`}>{l('Descubrir dispositivos en la red local')}</span
        >
      </div>
      <button class="primary-button" disabled={busy || !label.trim() || !ip} onclick={start}
        ><Icon name="link" size={18} />{l('Activar NB Mesh')}</button
      >
    </div>
  {:else}
    <div class="mesh-active-summary">
      <span class="small-dot"></span><span
        >{l(
          status.discoveryActive
            ? 'Descubrimiento activo'
            : 'Sin descubrimiento. Puedes usar la invitación manual.'
        )}</span
      ><button class="plain-button" disabled={busy} onclick={stop}>{l('Desactivar')}</button>
    </div>
    <p class="setting-help mesh-address">
      {l('Dirección de este equipo')}:
      {#if status.listenAddress}<CopyValue
          value={status.listenAddress}
          {locale}
        />{/if}{#if status.ephemeral}
        · {l('Identidad temporal de esta sesión')}{/if}
    </p>
    <div class="mesh-actions">
      <button
        class="primary-button"
        disabled={busy || status.pending.length > 0}
        onclick={createInvitation}><Icon name="qr" size={18} />{l('Vincular dispositivo')}</button
      >
      <button
        class="outline-button"
        disabled={busy || status.pending.length > 0}
        onclick={() => manualDialog.showModal()}>{l('Introduce una invitación')}</button
      >
    </div>
    {#if status.invitationExpiresAt && !invitation}<p class="setting-help">
        {l('Hay una invitación activa. Puedes cancelarla o crear otra.')}
        <button class="plain-button" disabled={busy} onclick={cancelInvitation}
          >{l('Cancelar invitación')}</button
        >
      </p>{/if}
  {/if}
  {#if status}
    <div class="mesh-devices">
      <h3>{l('Dispositivos vinculados')}</h3>
      {#if status.peers.length === 0 && status.pending.length === 0}<div
          class="empty-state mesh-empty"
        >
          <Icon name="device" size={30} />
          <p>{l('Sin dispositivos vinculados.')}</p>
        </div>{/if}
      {#each status.pending as p (p.id)}
        {#if !invitation}<div class="mesh-device mesh-pending">
            <div class="mesh-device-heading">
              <Icon name="device" size={22} />
              <div>
                <h4>{etiqueta(p.label)}</h4>
                <span>{l('Esperando confirmación')}</span>
              </div>
            </div>
            <code class="mesh-fingerprint">{p.peerId}</code>{@render pendingControls(p)}
          </div>{/if}
      {/each}
      {#each status.peers as peer (peer.id)}
        <div
          class="mesh-device"
          data-peer-id={peer.id}
          data-peer-state={peer.revoked ? 'revoked' : peer.online ? 'online' : 'offline'}
        >
          <div class="mesh-device-heading">
            <Icon name="device" size={22} />
            <div>
              <h4>{etiqueta(peer.label)}</h4>
              <p>
                <span class="small-dot" class:muted={!peer.online}></span>{l(
                  peer.revoked ? 'Revocado' : peer.online ? 'En línea' : 'Desconectado'
                )}
              </p>
            </div>
            <div class="mesh-actions">
              {#if !peer.revoked}<button
                  class="plain-button"
                  disabled={busy || !status.active || peer.online}
                  onclick={() =>
                    run(
                      { op: 'reconnect', peer_id: peer.id, address: addresses[peer.id] },
                      'Reconexión solicitada.'
                    )}>{l('Reconectar')}</button
                ><button
                  class="plain-button"
                  disabled={busy || !status.active}
                  onclick={() => {
                    revokeId = peer.id;
                    revokeDialog.showModal();
                  }}>{l('Revocar')}</button
                >{/if}
            </div>
          </div>
          <small>{l('Última actividad')}: {activity(peer.lastActivity)}</small>
          <p class="mesh-scopes">
            {peer.scopes.length ? l('NB Hub · Estado de conexión') : l('Sin funciones autorizadas')}
          </p>
          {#if peer.error && !peer.revoked}<p class="mesh-device-note">
              {l(meshError(peer.error))}
            </p>{/if}
          <div class="mesh-peer-meta">
            <CopyValue value={peer.id} {locale} />
            <label class="mesh-address-edit"
              >{l('Dirección actual (opcional)')}<input
                value={addresses[peer.id] ?? ''}
                placeholder={peer.address}
                maxlength="64"
                spellcheck="false"
                onchange={(event) => (addresses[peer.id] = event.currentTarget.value)}
              /></label
            >
          </div>
        </div>
      {/each}
    </div>
    {#if status.active && unknownDiscovered.length}<div class="mesh-discovered">
        <h3>{l('Detectados en la red')} · {unknownDiscovered.length}</h3>
        <p class="setting-help">
          {l('El descubrimiento no verifica la identidad ni concede permisos.')}
        </p>
        {#each unknownDiscovered as found (found.id)}<div>
            <strong>{etiqueta(found.label)}</strong><CopyValue
              value={found.address}
              {locale}
            /><small>{l('Sin verificar')}</small>
          </div>{/each}
      </div>{/if}
  {/if}
</section>
<dialog
  bind:this={pairDialog}
  class="modal mesh-dialog"
  aria-labelledby="mesh-pair-title"
  oncancel={(event) => {
    event.preventDefault();
    void cancelInvitation();
  }}
>
  <div class="modal-heading">
    <h2 id="mesh-pair-title">
      {l(status?.pending.length ? 'Confirmar dispositivo' : 'Vincular dispositivo')}
    </h2>
    <button
      class="icon-button"
      aria-label={l('Cancelar invitación')}
      disabled={busy}
      onclick={cancelInvitation}><Icon name="close" /></button
    >
  </div>
  {#if invitation}
    {#if status?.pending[0]}<h3>{etiqueta(status.pending[0].label)}</h3>
      <code class="mesh-fingerprint">{status.pending[0].peerId}</code>{@render pendingControls(
        status.pending[0]
      )}
    {:else if seconds > 0}<div
        class="mesh-qr"
        role="img"
        aria-label={l('Código QR de emparejamiento')}
      >
        {@html invitation.qr_svg}
      </div>
      <p class="mesh-expiry" role="status">{l('Caduca en')} {seconds} s · {l('Un solo uso')}</p>
      <p>{l('Escanea el QR desde el otro dispositivo o introduce la invitación manual.')}</p>
      <div class="mesh-manual-data">
        <span
          >{l('Dirección y puerto')}:
          <strong class="mesh-copyable">{status?.listenAddress}</strong></span
        ><label
          >{l('Invitación manual')}<textarea
            readonly
            value={invitation.uri}
            rows="4"
            class="mesh-copyable"
            spellcheck="false"></textarea></label
        ><small>{l('Huella de este equipo')}</small>{#if status?.identity}<CopyValue
            value={status.identity}
            {locale}
          />{/if}
      </div>
    {:else}<div class="empty-state">
        <Icon name="qr" size={32} />
        <p>{l('La invitación ha caducado.')}</p>
        <button class="primary-button" disabled={busy} onclick={createInvitation}
          >{l('Crear otra invitación')}</button
        >
      </div>{/if}
  {/if}
</dialog>
<dialog
  bind:this={manualDialog}
  class="modal mesh-manual-dialog"
  aria-labelledby="mesh-manual-title"
>
  <div class="modal-heading">
    <h2 id="mesh-manual-title">{l('Invitación manual')}</h2>
    <button class="icon-button" aria-label={l('Cancelar')} onclick={() => manualDialog.close()}
      ><Icon name="close" /></button
    >
  </div>
  <form
    class="mesh-manual"
    onsubmit={(e) => {
      e.preventDefault();
      void join();
    }}
  >
    <textarea
      bind:value={manual}
      rows="4"
      maxlength="2048"
      placeholder="nbmesh:v1:…"
      aria-label={l('Invitación manual')}
      spellcheck="false"
      autocomplete="off"></textarea>
    <p class="setting-help">
      {l('Incluye dirección, huella y código. Funciona sin descubrimiento local.')}
    </p>
    <div class="modal-actions">
      <button type="button" class="plain-button" onclick={() => manualDialog.close()}
        >{l('Cancelar')}</button
      >
      <button
        class="primary-button"
        disabled={busy || joining || !manual.trim() || (status?.pending.length ?? 0) > 0}
        type="submit">{l(joining ? 'Conectando…' : 'Revisar invitación')}</button
      >
    </div>
  </form>
</dialog>
<dialog bind:this={revokeDialog} class="modal" aria-labelledby="mesh-revoke-title">
  <h2 id="mesh-revoke-title">{l('Revocar dispositivo')}</h2>
  <p>
    {l(
      'Se cerrarán sus conexiones y no podrá reconectarse con esta identidad. Los datos de tus aplicaciones se conservan.'
    )}
  </p>
  <div class="modal-actions">
    <button class="plain-button" onclick={() => revokeDialog.close()}>{l('Cancelar')}</button
    ><button class="primary-button" disabled={busy} onclick={revoke}>{l('Revocar')}</button>
  </div>
</dialog>
