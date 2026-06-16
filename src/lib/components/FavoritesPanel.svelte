<script lang="ts">
  import { Bookmark, Database, Download, Save, Trash2, Upload } from '@lucide/svelte';
  import StatusBadge from '$lib/components/StatusBadge.svelte';
  import {
    exportFavoritesJson,
    favoriteDraftForItem,
    favoriteForItem,
    favoritesStore,
    importFavoritesJson,
    loadFavoritesWorkspace,
    removeFavorite,
    saveFavorite,
    seedSampleCatalog,
    setFavoriteDraft,
    setFavoritesImportPayload
  } from '$lib/stores/favorites.svelte';
  import type { CatalogItemRecord, FavoriteRecord, HealthStatus, VersionStatus } from '$lib/types/ipc';

  type HealthFilter = 'all' | 'none' | HealthStatus;
  type VersionFilter = 'all' | 'none' | VersionStatus;

  let healthFilter = $state<HealthFilter>('all');
  let versionFilter = $state<VersionFilter>('all');

  const savedFavorites = $derived(favoritesStore.favorites?.favorites ?? []);
  const visibleFavorites = $derived(savedFavorites.filter(matchesStatusFilters));
  const healthLinkedCount = $derived(savedFavorites.filter((favorite) => favorite.latestHealth).length);
  const versionLinkedCount = $derived(savedFavorites.filter((favorite) => favorite.latestVersion).length);

  $effect(() => {
    void loadFavoritesWorkspace();
  });

  function draftNote(item: CatalogItemRecord): string {
    return favoriteDraftForItem(item.id).note;
  }

  function draftTags(item: CatalogItemRecord): string {
    return favoriteDraftForItem(item.id).tagsText;
  }

  function matchesStatusFilters(favorite: FavoriteRecord): boolean {
    const healthMatches =
      healthFilter === 'all' ||
      (healthFilter === 'none' && !favorite.latestHealth) ||
      favorite.latestHealth?.status === healthFilter;
    const versionMatches =
      versionFilter === 'all' ||
      (versionFilter === 'none' && !favorite.latestVersion) ||
      favorite.latestVersion?.status === versionFilter;
    return healthMatches && versionMatches;
  }

  function healthLabel(favorite: FavoriteRecord): string {
    return favorite.latestHealth?.status ?? 'not checked';
  }

  function versionLabel(favorite: FavoriteRecord): string {
    return favorite.latestVersion?.status ?? 'not checked';
  }
</script>

<section class="favorites-panel" aria-label="Favorites">
  <div class="panel-heading">
    <div>
      <h2>Favorites</h2>
      <p>{favoritesStore.source === 'tauri' ? 'Tauri command boundary' : 'Browser preview fallback'}</p>
    </div>
    <button type="button" onclick={() => seedSampleCatalog()} disabled={favoritesStore.saving}>
      <Database size={16} aria-hidden="true" />
      Seed sample catalog
    </button>
  </div>

  {#if favoritesStore.loading && !favoritesStore.catalog}
    <div class="panel">Loading favorites...</div>
  {:else if favoritesStore.error}
    <div class="error-panel" role="alert">
      <strong>{favoritesStore.error.code}</strong>
      <p>{favoritesStore.error.message}</p>
    </div>
  {/if}

  {#if favoritesStore.catalog && favoritesStore.favorites}
    <section class="summary-grid" aria-label="Favorites summary">
      <article>
        <span>Catalog items</span>
        <strong>{favoritesStore.catalog.summary.total}</strong>
      </article>
      <article>
        <span>Favorites</span>
        <strong>{favoritesStore.favorites.summary.total}</strong>
      </article>
      <article>
        <span>Tagged</span>
        <strong>{favoritesStore.favorites.summary.tagged}</strong>
      </article>
      <article>
        <span>Health linked</span>
        <strong>{healthLinkedCount}/{favoritesStore.favorites.summary.total}</strong>
      </article>
      <article>
        <span>Version linked</span>
        <strong>{versionLinkedCount}/{favoritesStore.favorites.summary.total}</strong>
      </article>
    </section>

    <section class="catalog-list" aria-label="Catalog favorite candidates">
      {#if favoritesStore.catalog.items.length === 0}
        <div class="empty-row">No catalog items available.</div>
      {:else}
        {#each favoritesStore.catalog.items as item (item.id)}
          {@const favorite = favoriteForItem(item.id)}
          <article class="catalog-row">
            <div class="item-main">
              <div class="title-row">
                <h3>{item.name}</h3>
                <StatusBadge status={favorite ? 'ok' : 'manualOnly'} />
              </div>
              <p>{item.summary}</p>
              <div class="meta-row">
                <code>{item.itemType}</code>
                <span>{item.sourceLabel}</span>
                <span>{item.metadata.keys.join(', ')}</span>
              </div>
            </div>

            <div class="favorite-form">
              <label>
                <span>Note</span>
                <textarea
                  value={draftNote(item)}
                  placeholder="Short local note"
                  maxlength="240"
                  rows="2"
                  oninput={(event) => setFavoriteDraft(item.id, { note: event.currentTarget.value })}
                ></textarea>
              </label>
              <label>
                <span>Tags</span>
                <input
                  value={draftTags(item)}
                  placeholder="sample, review"
                  oninput={(event) => setFavoriteDraft(item.id, { tagsText: event.currentTarget.value })}
                />
              </label>
              <div class="row-actions">
                <button type="button" onclick={() => saveFavorite(item.id)} disabled={favoritesStore.saving}>
                  {#if favorite}
                    <Save size={16} aria-hidden="true" />
                    Save changes
                  {:else}
                    <Bookmark size={16} aria-hidden="true" />
                    Favorite
                  {/if}
                </button>
                {#if favorite}
                  <button type="button" onclick={() => removeFavorite(favorite)} disabled={favoritesStore.saving}>
                    <Trash2 size={16} aria-hidden="true" />
                    Remove
                  </button>
                {/if}
              </div>
            </div>
          </article>
        {/each}
      {/if}
    </section>

    <section class="favorite-list" aria-label="Saved favorites">
      <div class="panel-title">
        <Save size={16} aria-hidden="true" />
        <h3>Saved Favorites</h3>
      </div>
      <div class="status-filters" aria-label="Favorite status filters">
        <label>
          <span>Health</span>
          <select bind:value={healthFilter}>
            <option value="all">All</option>
            <option value="ok">OK</option>
            <option value="broken">Broken</option>
            <option value="authRequired">Auth required</option>
            <option value="unknown">Unknown</option>
            <option value="none">Not checked</option>
          </select>
        </label>
        <label>
          <span>Version</span>
          <select bind:value={versionFilter}>
            <option value="all">All</option>
            <option value="current">Current</option>
            <option value="outdated">Outdated</option>
            <option value="unknown">Unknown</option>
            <option value="none">Not checked</option>
          </select>
        </label>
      </div>
      {#if favoritesStore.favorites.favorites.length === 0}
        <div class="empty-inline">No favorites saved.</div>
      {:else if visibleFavorites.length === 0}
        <div class="empty-inline">No favorites match the selected status.</div>
      {:else}
        <div class="saved-favorites">
          {#each visibleFavorites as favorite (favorite.item.id)}
            <article class="saved-row">
              <div class="item-main">
                <div class="title-row">
                  <h3>{favorite.item.name}</h3>
                  <StatusBadge status="ok" />
                </div>
                <p>{favorite.item.summary}</p>
                <div class="meta-row">
                  <code>{favorite.item.itemType}</code>
                  <span>{favorite.item.sourceLabel}</span>
                  <span>Updated {new Date(favorite.updatedAt).toLocaleString()}</span>
                </div>
                <div class="status-row">
                  <span
                    class="status-chip"
                    class:ok={favorite.latestHealth?.status === 'ok'}
                    class:warning={favorite.latestHealth?.status === 'authRequired'}
                    class:danger={favorite.latestHealth?.status === 'broken'}
                    class:unknown={!favorite.latestHealth || favorite.latestHealth.status === 'unknown'}
                  >
                    Health {healthLabel(favorite)}
                  </span>
                  <span
                    class="status-chip"
                    class:ok={favorite.latestVersion?.status === 'current'}
                    class:warning={favorite.latestVersion?.status === 'outdated'}
                    class:unknown={!favorite.latestVersion || favorite.latestVersion.status === 'unknown'}
                  >
                    Version {versionLabel(favorite)}
                  </span>
                </div>
              </div>

              <div class="favorite-form compact">
                <label>
                  <span>Note</span>
                  <textarea
                    value={draftNote(favorite.item)}
                    placeholder="Short local note"
                    maxlength="240"
                    rows="2"
                    oninput={(event) => setFavoriteDraft(favorite.item.id, { note: event.currentTarget.value })}
                  ></textarea>
                </label>
                <label>
                  <span>Tags</span>
                  <input
                    value={draftTags(favorite.item)}
                    placeholder="sample, review"
                    oninput={(event) => setFavoriteDraft(favorite.item.id, { tagsText: event.currentTarget.value })}
                  />
                </label>
                <div class="row-actions">
                  <button type="button" onclick={() => saveFavorite(favorite.item.id)} disabled={favoritesStore.saving}>
                    <Save size={16} aria-hidden="true" />
                    Save metadata
                  </button>
                  <button type="button" onclick={() => removeFavorite(favorite)} disabled={favoritesStore.saving}>
                    <Trash2 size={16} aria-hidden="true" />
                    Remove
                  </button>
                </div>
              </div>
            </article>
          {/each}
        </div>
      {/if}
    </section>

    <section class="transfer-panel" aria-label="Favorites JSON import export">
      <div class="panel-title">
        <Download size={16} aria-hidden="true" />
        <h3>JSON Transfer</h3>
      </div>

      <div class="transfer-grid">
        <div class="transfer-column">
          <div class="transfer-heading">
            <h4>Export</h4>
            <button type="button" onclick={() => exportFavoritesJson()} disabled={favoritesStore.saving}>
              <Download size={16} aria-hidden="true" />
              Export JSON
            </button>
          </div>
          <label>
            <span>Payload</span>
            <textarea
              readonly
              rows="8"
              value={favoritesStore.exportPayload}
              placeholder="Exported favorites JSON"
            ></textarea>
          </label>
        </div>

        <div class="transfer-column">
          <div class="transfer-heading">
            <h4>Import</h4>
            <button type="button" onclick={() => importFavoritesJson()} disabled={favoritesStore.saving}>
              <Upload size={16} aria-hidden="true" />
              Import JSON
            </button>
          </div>
          <label>
            <span>Payload</span>
            <textarea
              rows="8"
              value={favoritesStore.importPayload}
              placeholder="Paste favorites JSON"
              oninput={(event) => setFavoritesImportPayload(event.currentTarget.value)}
            ></textarea>
          </label>
          {#if favoritesStore.importSummary}
            <div class="import-summary" aria-label="Import summary">
              <code>created {favoritesStore.importSummary.created}</code>
              <code>updated {favoritesStore.importSummary.updated}</code>
              <code>missing {favoritesStore.importSummary.skippedMissingCatalog}</code>
              <code>duplicate {favoritesStore.importSummary.skippedDuplicate}</code>
            </div>
          {/if}
        </div>
      </div>
    </section>
  {/if}
</section>

<style>
  .favorites-panel {
    display: grid;
    gap: 12px;
  }

  .panel-heading,
  .title-row,
  .row-actions,
  .meta-row,
  .status-row,
  .panel-title {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .panel-heading {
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

  h3 {
    color: var(--color-text);
    font-size: 14px;
    font-weight: 700;
  }

  h4 {
    margin: 0;
    color: var(--color-text);
    font-size: 13px;
    font-weight: 700;
  }

  .panel-heading p,
  .item-main p,
  .meta-row,
  .status-row,
  .empty-row,
  .empty-inline {
    color: var(--color-muted);
    font-size: 12px;
  }

  .summary-grid {
    display: grid;
    grid-template-columns: repeat(5, minmax(120px, 1fr));
    gap: 12px;
  }

  .summary-grid article,
  .catalog-row,
  .favorite-list,
  .transfer-panel,
  .panel,
  .error-panel,
  .empty-row {
    border: 1px solid var(--color-border);
    border-radius: 8px;
    background: var(--color-surface);
  }

  .summary-grid article {
    display: grid;
    gap: 6px;
    min-height: 72px;
    padding: 14px;
  }

  .summary-grid span,
  label span {
    color: var(--color-muted);
    font-size: 12px;
  }

  .summary-grid strong {
    overflow-wrap: anywhere;
    color: var(--color-text);
    font-size: 16px;
  }

  .catalog-list {
    display: grid;
    gap: 8px;
  }

  .catalog-row {
    display: grid;
    grid-template-columns: minmax(280px, 1fr) minmax(320px, 0.9fr);
    gap: 14px;
    padding: 14px;
  }

  .item-main,
  .favorite-form {
    display: grid;
    gap: 10px;
    min-width: 0;
  }

  .title-row {
    justify-content: space-between;
  }

  .meta-row {
    flex-wrap: wrap;
  }

  label {
    display: grid;
    gap: 6px;
    color: var(--color-text);
    font-size: 13px;
  }

  input,
  select,
  textarea {
    min-height: 34px;
    min-width: 0;
    padding: 0 10px;
    border: 1px solid var(--color-border);
    border-radius: 6px;
    background: #ffffff;
    color: var(--color-text);
    font: inherit;
  }

  select {
    cursor: pointer;
  }

  textarea {
    min-height: 58px;
    padding: 8px 10px;
    resize: vertical;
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

  code {
    padding: 4px 7px;
    border: 1px solid var(--color-border);
    border-radius: 6px;
    background: #f6f8fa;
    color: var(--color-text);
    font-family: var(--font-mono);
    font-size: 12px;
  }

  .favorite-list {
    display: grid;
    gap: 12px;
    padding: 16px;
  }

  .status-filters {
    display: grid;
    grid-template-columns: repeat(2, minmax(160px, 1fr));
    gap: 10px;
  }

  .status-row {
    flex-wrap: wrap;
  }

  .status-chip {
    display: inline-flex;
    align-items: center;
    min-height: 24px;
    padding: 0 8px;
    border: 1px solid var(--color-border);
    border-radius: 999px;
    background: #f6f8fa;
    color: var(--color-muted);
    white-space: nowrap;
  }

  .status-chip.ok {
    border-color: rgba(26, 127, 55, 0.32);
    background: rgba(26, 127, 55, 0.08);
    color: var(--color-success);
  }

  .status-chip.warning {
    border-color: rgba(154, 103, 0, 0.32);
    background: rgba(154, 103, 0, 0.08);
    color: var(--color-warning);
  }

  .status-chip.danger {
    border-color: rgba(207, 34, 46, 0.3);
    background: rgba(207, 34, 46, 0.08);
    color: var(--color-danger);
  }

  .transfer-panel {
    display: grid;
    gap: 12px;
    padding: 16px;
  }

  .transfer-grid {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 14px;
  }

  .transfer-column {
    display: grid;
    gap: 10px;
    min-width: 0;
  }

  .transfer-heading,
  .import-summary {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .transfer-heading {
    justify-content: space-between;
  }

  .import-summary {
    flex-wrap: wrap;
  }

  .saved-favorites {
    display: grid;
    gap: 0;
  }

  .saved-row {
    display: grid;
    grid-template-columns: minmax(240px, 1fr) minmax(320px, 0.9fr);
    gap: 14px;
    padding: 14px 0;
    border-top: 1px solid var(--color-border);
  }

  .saved-row:first-child {
    padding-top: 0;
    border-top: 0;
  }

  .saved-row:last-child {
    padding-bottom: 0;
  }

  .favorite-form.compact {
    gap: 8px;
  }

  .panel,
  .error-panel,
  .empty-row {
    padding: 16px;
  }

  .error-panel {
    border-color: rgba(207, 34, 46, 0.3);
    background: rgba(207, 34, 46, 0.06);
    color: var(--color-danger);
  }

  .error-panel p {
    margin-top: 6px;
    color: var(--color-text);
  }

  @media (max-width: 1200px) {
    .summary-grid,
    .catalog-row,
    .saved-row,
    .transfer-grid {
      grid-template-columns: 1fr;
    }
  }
</style>
