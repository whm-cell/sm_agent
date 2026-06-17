<script lang="ts">
  import { Database, KeyRound, RotateCcw, Save, Trash2 } from '@lucide/svelte';
  import { onMount } from 'svelte';
  import StatusBadge from '$lib/components/StatusBadge.svelte';
  import { supportedLocales, t } from '$lib/i18n/i18n.svelte';
  import { appErrorMessage, storageMessageLabel } from '$lib/i18n/labels';
  import {
    clearProviderKey,
    loadSettings,
    resetSettings,
    saveProviderKey,
    saveSettings,
    setSettingsLocale,
    setProviderKeyDraft,
    settingsStore
  } from '$lib/stores/settings.svelte';
  import type { AppLocale } from '$lib/types/ipc';

  onMount(() => {
    void loadSettings();
  });
</script>

<section class="settings-panel" aria-label={t('settings.title')}>
  <div class="panel-heading">
    <div>
      <h2>{t('settings.title')}</h2>
      <p>{settingsStore.source === 'tauri' ? t('app.tauriBoundary') : t('app.browserPreviewFallback')}</p>
    </div>
    {#if settingsStore.state}
      <StatusBadge status={settingsStore.state.storage.health === 'ok' ? 'ok' : 'unknown'} />
    {/if}
  </div>

  {#if settingsStore.loading && !settingsStore.state}
    <div class="panel">{t('settings.loading')}</div>
  {:else if settingsStore.error}
    <div class="error-panel" role="alert">
      <strong>{settingsStore.error.code}</strong>
      <p>{appErrorMessage(settingsStore.error)}</p>
    </div>
  {:else if settingsStore.state && settingsStore.draft}
    <section class="storage-card" aria-label={t('settings.storage')}>
      <div class="panel-title">
        <Database size={16} aria-hidden="true" />
        <h3>{t('settings.storage')}</h3>
      </div>
      <dl>
        <div>
          <dt>{t('settings.database')}</dt>
          <dd>{settingsStore.state.storage.databaseFileName}</dd>
        </div>
        <div>
          <dt>{t('settings.schema')}</dt>
          <dd>{settingsStore.state.storage.schemaVersion}</dd>
        </div>
        <div>
          <dt>{t('settings.updated')}</dt>
          <dd>{settingsStore.state.settings.updatedAt}</dd>
        </div>
      </dl>
      <p>{storageMessageLabel(settingsStore.state.storage.message)}</p>
    </section>

    <section class="settings-grid" aria-label={t('settings.localForm')}>
      <label>
        <span>{t('settings.language')}</span>
        <select
          value={settingsStore.draft.locale}
          onchange={(event) => setSettingsLocale(event.currentTarget.value as AppLocale)}
        >
          {#each supportedLocales as locale}
            <option value={locale}>{locale === 'zh-CN' ? t('locale.zhCN') : t('locale.enUS')}</option>
          {/each}
        </select>
      </label>

      <label>
        <span>{t('settings.network')}</span>
        <input bind:checked={settingsStore.draft.networkEnabled} type="checkbox" />
      </label>

      <label>
        <span>{t('settings.manualSync')}</span>
        <input bind:checked={settingsStore.draft.manualSyncOnly} type="checkbox" />
      </label>

      <label>
        <span>{t('settings.aiExplain')}</span>
        <input bind:checked={settingsStore.draft.aiExplainEnabled} type="checkbox" />
      </label>

      <label>
        <span>{t('settings.cacheTtl')}</span>
        <input bind:value={settingsStore.draft.cacheTtlMinutes} min="5" max="10080" step="5" type="number" />
      </label>

      <label>
        <span>{t('settings.safeOutput')}</span>
        <select bind:value={settingsStore.draft.safeOutputPolicy}>
          <option value="bounded">{t('settings.safeOutputBounded')}</option>
          <option value="redactedOnly">{t('settings.safeOutputRedactedOnly')}</option>
        </select>
      </label>
    </section>

    <section class="secret-grid" aria-label={t('settings.secretStatus')}>
      <article>
        <span>{t('settings.aiProviderKey')}</span>
        <strong>{settingsStore.state.settings.secrets.aiProviderKeyConfigured ? t('settings.configured') : t('settings.missing')}</strong>
      </article>
      <article>
        <span>{t('settings.githubToken')}</span>
        <strong>{settingsStore.state.settings.secrets.githubTokenConfigured ? t('settings.configured') : t('settings.missing')}</strong>
      </article>
      <article>
        <span>{t('settings.mcpAuthToken')}</span>
        <strong>{settingsStore.state.settings.secrets.mcpAuthTokenConfigured ? t('settings.configured') : t('settings.missing')}</strong>
      </article>
    </section>

    {#if settingsStore.providerStatus}
      <section class="provider-card" aria-label={t('settings.providerKeySource')}>
        <div class="panel-title">
          <KeyRound size={16} aria-hidden="true" />
          <h3>{t('settings.aiProvider')}</h3>
          <StatusBadge status={settingsStore.providerStatus.key.configured ? 'ok' : 'manualOnly'} />
        </div>

        <dl>
          <div>
            <dt>{t('settings.profile')}</dt>
            <dd>{settingsStore.providerStatus.activeProfile.id}</dd>
          </div>
          <div>
            <dt>{t('settings.model')}</dt>
            <dd>{settingsStore.providerStatus.activeProfile.model}</dd>
          </div>
          <div>
            <dt>{t('settings.keySource')}</dt>
            <dd>{settingsStore.providerStatus.key.sourceToken}</dd>
          </div>
          <div>
            <dt>{t('settings.localFile')}</dt>
            <dd>{settingsStore.providerStatus.key.localFileName}</dd>
          </div>
        </dl>

        <div class="provider-form">
          <label>
            <span>{t('settings.apiKey')}</span>
            <input
              autocomplete="off"
              type="password"
              value={settingsStore.providerKeyDraft}
              oninput={(event) => setProviderKeyDraft(event.currentTarget.value)}
            />
          </label>

          <div class="provider-actions">
            <button
              class="primary"
              type="button"
              onclick={() => saveProviderKey()}
              disabled={settingsStore.saving || settingsStore.providerKeyDraft.trim().length === 0}
            >
              <Save size={16} aria-hidden="true" />
              {t('settings.saveKey')}
            </button>
            <button type="button" onclick={() => clearProviderKey()} disabled={settingsStore.saving}>
              <Trash2 size={16} aria-hidden="true" />
              {t('settings.clear')}
            </button>
          </div>
        </div>
      </section>
    {/if}

    <div class="actions">
      <button type="button" onclick={() => resetSettings()} disabled={settingsStore.saving}>
        <RotateCcw size={16} aria-hidden="true" />
        {t('settings.reset')}
      </button>
      <button class="primary" type="button" onclick={() => saveSettings()} disabled={settingsStore.saving}>
        <Save size={16} aria-hidden="true" />
        {t('settings.save')}
      </button>
    </div>
  {/if}
</section>

<style>
  .settings-panel {
    display: grid;
    gap: 12px;
  }

  .panel-heading {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 16px;
  }

  h2,
  h3,
  p {
    margin: 0;
  }

  h2 {
    color: var(--color-text);
    font-size: 18px;
    font-weight: 700;
  }

  .panel-heading p,
  .storage-card p {
    color: var(--color-muted);
    font-size: 12px;
  }

  .storage-card,
  .provider-card,
  .settings-grid,
  .secret-grid,
  .panel,
  .error-panel {
    border: 1px solid var(--color-border);
    border-radius: 8px;
    background: var(--color-surface);
  }

  .storage-card,
  .provider-card {
    display: grid;
    gap: 12px;
    padding: 16px;
  }

  .panel-title {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .panel-title h3 {
    color: var(--color-text);
    font-size: 14px;
    font-weight: 700;
  }

  dl {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: 10px;
    margin: 0;
  }

  dt {
    color: var(--color-muted);
    font-size: 12px;
  }

  dd {
    overflow-wrap: anywhere;
    margin: 4px 0 0;
    color: var(--color-text);
    font-family: var(--font-mono);
    font-size: 12px;
  }

  .settings-grid {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: 12px;
    padding: 16px;
  }

  label {
    display: grid;
    gap: 8px;
    color: var(--color-text);
    font-size: 13px;
  }

  label span {
    color: var(--color-muted);
  }

  input,
  select {
    min-height: 34px;
    border: 1px solid var(--color-border);
    border-radius: 6px;
    background: #ffffff;
    color: var(--color-text);
    font: inherit;
  }

  input[type='checkbox'] {
    width: 18px;
    min-height: 18px;
  }

  input[type='number'],
  select {
    padding: 0 10px;
  }

  .secret-grid {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: 1px;
    overflow: hidden;
  }

  .secret-grid article {
    display: grid;
    gap: 6px;
    min-height: 72px;
    padding: 14px;
    background: var(--color-surface);
  }

  .secret-grid span {
    color: var(--color-muted);
    font-size: 12px;
  }

  .secret-grid strong {
    color: var(--color-text);
    font-size: 14px;
  }

  .actions {
    display: flex;
    justify-content: flex-end;
    gap: 8px;
  }

  .provider-form {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto;
    align-items: end;
    gap: 12px;
  }

  .provider-actions {
    display: flex;
    gap: 8px;
  }

  button {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 8px;
    min-height: 34px;
    padding: 0 12px;
    border: 1px solid var(--color-border);
    border-radius: 6px;
    background: var(--color-surface);
    color: var(--color-text);
    font: inherit;
    cursor: pointer;
  }

  button:disabled {
    cursor: default;
    opacity: 0.6;
  }

  .primary {
    border-color: rgba(9, 105, 218, 0.4);
    background: #0969da;
    color: #ffffff;
  }

  .panel,
  .error-panel {
    padding: 16px;
  }

  .error-panel {
    border-color: rgba(207, 34, 46, 0.3);
    background: rgba(207, 34, 46, 0.06);
    color: var(--color-danger);
  }

  @media (max-width: 1100px) {
    dl,
    .settings-grid,
    .secret-grid,
    .provider-form {
      grid-template-columns: 1fr;
    }
  }
</style>
