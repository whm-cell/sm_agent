<script lang="ts">
  import { Database, KeyRound, RotateCcw, Save, Trash2 } from '@lucide/svelte';
  import StatusBadge from '$lib/components/StatusBadge.svelte';
  import {
    clearProviderKey,
    loadSettings,
    resetSettings,
    saveProviderKey,
    saveSettings,
    setProviderKeyDraft,
    settingsStore
  } from '$lib/stores/settings.svelte';

  $effect(() => {
    void loadSettings();
  });
</script>

<section class="settings-panel" aria-label="Settings">
  <div class="panel-heading">
    <div>
      <h2>Settings</h2>
      <p>{settingsStore.source === 'tauri' ? 'Tauri command boundary' : 'Browser preview fallback'}</p>
    </div>
    {#if settingsStore.state}
      <StatusBadge status={settingsStore.state.storage.health === 'ok' ? 'ok' : 'unknown'} />
    {/if}
  </div>

  {#if settingsStore.loading && !settingsStore.state}
    <div class="panel">Loading settings...</div>
  {:else if settingsStore.error}
    <div class="error-panel" role="alert">
      <strong>{settingsStore.error.code}</strong>
      <p>{settingsStore.error.message}</p>
    </div>
  {:else if settingsStore.state && settingsStore.draft}
    <section class="storage-card" aria-label="Storage">
      <div class="panel-title">
        <Database size={16} aria-hidden="true" />
        <h3>Storage</h3>
      </div>
      <dl>
        <div>
          <dt>Database</dt>
          <dd>{settingsStore.state.storage.databaseFileName}</dd>
        </div>
        <div>
          <dt>Schema</dt>
          <dd>{settingsStore.state.storage.schemaVersion}</dd>
        </div>
        <div>
          <dt>Updated</dt>
          <dd>{settingsStore.state.settings.updatedAt}</dd>
        </div>
      </dl>
      <p>{settingsStore.state.storage.message}</p>
    </section>

    <section class="settings-grid" aria-label="Local settings form">
      <label>
        <span>Network</span>
        <input bind:checked={settingsStore.draft.networkEnabled} type="checkbox" />
      </label>

      <label>
        <span>Manual sync</span>
        <input bind:checked={settingsStore.draft.manualSyncOnly} type="checkbox" />
      </label>

      <label>
        <span>AI explain</span>
        <input bind:checked={settingsStore.draft.aiExplainEnabled} type="checkbox" />
      </label>

      <label>
        <span>Cache TTL</span>
        <input bind:value={settingsStore.draft.cacheTtlMinutes} min="5" max="10080" step="5" type="number" />
      </label>

      <label>
        <span>Safe output</span>
        <select bind:value={settingsStore.draft.safeOutputPolicy}>
          <option value="bounded">Bounded</option>
          <option value="redactedOnly">Redacted only</option>
        </select>
      </label>
    </section>

    <section class="secret-grid" aria-label="Secret status">
      <article>
        <span>AI provider key</span>
        <strong>{settingsStore.state.settings.secrets.aiProviderKeyConfigured ? 'Configured' : 'Missing'}</strong>
      </article>
      <article>
        <span>GitHub token</span>
        <strong>{settingsStore.state.settings.secrets.githubTokenConfigured ? 'Configured' : 'Missing'}</strong>
      </article>
      <article>
        <span>MCP auth token</span>
        <strong>{settingsStore.state.settings.secrets.mcpAuthTokenConfigured ? 'Configured' : 'Missing'}</strong>
      </article>
    </section>

    {#if settingsStore.providerStatus}
      <section class="provider-card" aria-label="AI provider key source">
        <div class="panel-title">
          <KeyRound size={16} aria-hidden="true" />
          <h3>AI Provider</h3>
          <StatusBadge status={settingsStore.providerStatus.key.configured ? 'ok' : 'manualOnly'} />
        </div>

        <dl>
          <div>
            <dt>Profile</dt>
            <dd>{settingsStore.providerStatus.activeProfile.id}</dd>
          </div>
          <div>
            <dt>Model</dt>
            <dd>{settingsStore.providerStatus.activeProfile.model}</dd>
          </div>
          <div>
            <dt>Key source</dt>
            <dd>{settingsStore.providerStatus.key.sourceToken}</dd>
          </div>
          <div>
            <dt>Local file</dt>
            <dd>{settingsStore.providerStatus.key.localFileName}</dd>
          </div>
        </dl>

        <div class="provider-form">
          <label>
            <span>API key</span>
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
              Save key
            </button>
            <button type="button" onclick={() => clearProviderKey()} disabled={settingsStore.saving}>
              <Trash2 size={16} aria-hidden="true" />
              Clear
            </button>
          </div>
        </div>
      </section>
    {/if}

    <div class="actions">
      <button type="button" onclick={() => resetSettings()} disabled={settingsStore.saving}>
        <RotateCcw size={16} aria-hidden="true" />
        Reset
      </button>
      <button class="primary" type="button" onclick={() => saveSettings()} disabled={settingsStore.saving}>
        <Save size={16} aria-hidden="true" />
        Save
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
