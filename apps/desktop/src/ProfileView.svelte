<!--
  @component
  Perfil de NB Hub: nombre y foto de la persona, que se abren desde el avatar de
  la cabecera. Los datos personales no viven en Ajustes.
-->
<script lang="ts">
  import * as api from './ipc';
  import type { UserProfile } from './ipc';
  import type { InterfacePreferences } from './interface';
  import { localize } from './messages';
  import { translate, type Message } from './i18n';
  let {
    ui,
    profile = null,
    onprofile,
    onnotice
  }: {
    ui: InterfacePreferences;
    profile?: UserProfile | null;
    onprofile?: (next: UserProfile) => void;
    onnotice: (text: string, variant: 'info' | 'success' | 'error') => void;
  } = $props();
  const t = (key: Message) => translate(ui.locale, key);
  let profileName = $state('');
  let profileEdited = $state(false);
  $effect(() => {
    if (!profileEdited && profile) profileName = profile.name;
  });
  async function saveProfileName() {
    const clean = profileName.trim();
    if (!profile || clean === profile.name) {
      profileEdited = false;
      return;
    }
    try {
      const next = await api.setUserName(clean);
      onprofile?.(next);
      profileName = next.name;
      profileEdited = false;
      onnotice(t('profileSaved'), 'success');
    } catch {
      onnotice(localize(ui.locale, 'No se pudo actualizar el perfil.'), 'error');
    }
  }
  async function resetProfileName() {
    try {
      const next = await api.restoreUserName();
      onprofile?.(next);
      profileName = next.name;
      profileEdited = false;
      onnotice(t('profileSaved'), 'success');
    } catch {
      onnotice(localize(ui.locale, 'No se pudo restaurar el nombre.'), 'error');
    }
  }
  async function pickProfilePhoto() {
    try {
      const next = await api.chooseUserPhoto();
      if (next) {
        onprofile?.(next);
        onnotice(t('profileSaved'), 'success');
      }
    } catch {
      onnotice(localize(ui.locale, 'No se pudo cambiar la foto.'), 'error');
    }
  }
  async function resetProfilePhoto() {
    try {
      const next = await api.restoreUserPhoto();
      onprofile?.(next);
      onnotice(t('profileSaved'), 'success');
    } catch {
      onnotice(localize(ui.locale, 'No se pudo cambiar la foto.'), 'error');
    }
  }
</script>

<div class="profile-view">
  <section class="settings-section" aria-labelledby="profile-title">
    <div class="section-heading">
      <h2 id="profile-title">{t('profile')}</h2>
      <p>{t('profileHelp')}</p>
    </div>
    <div class="profile-editor">
      <div class="profile-avatar-lg">
        {#if profile?.photoDataUrl}
          <img src={profile.photoDataUrl} alt="" draggable="false" />
        {:else}
          <span>{(profile?.name ?? 'N').slice(0, 1).toUpperCase()}</span>
        {/if}
      </div>
      <div class="profile-fields">
        <label class="profile-name-field">
          <span>{t('userName')}</span>
          <div class="mesh-name-row">
            <input
              bind:value={profileName}
              maxlength="60"
              autocomplete="off"
              oninput={() => (profileEdited = true)}
              onchange={saveProfileName}
            />
            {#if profile?.isCustomName || (profile && profileName.trim() !== profile.osName)}
              <button type="button" class="outline-button" onclick={resetProfileName}
                >{t('restoreName')}</button
              >
            {/if}
          </div>
        </label>
        <div class="section-actions">
          <button type="button" class="outline-button" onclick={pickProfilePhoto}
            >{t('changePhoto')}</button
          >
          {#if profile?.isCustomPhoto}
            <button type="button" class="outline-button" onclick={resetProfilePhoto}
              >{t('restorePhoto')}</button
            >
          {/if}
        </div>
      </div>
    </div>
  </section>
</div>

<style>
  .profile-view {
    display: grid;
    gap: var(--space-4, 1rem);
    max-width: 56rem;
  }
</style>
