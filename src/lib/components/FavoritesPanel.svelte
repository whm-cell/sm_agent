<script lang="ts">
  import { Bookmark, Database, Save, Trash2 } from '@lucide/svelte';
  import StatusBadge from '$lib/components/StatusBadge.svelte';
  import {
    favoriteForItem,
    favoritesStore,
    loadFavoritesWorkspace,
    removeFavorite,
    saveFavorite,
    seedSampleCatalog,
    setFavoriteDraft
  } from '$lib/stores/favorites.svelte';
  import type { CatalogItemRecord } from '$lib/types/ipc';

  $effect(() => {
    void loadFavoritesWorkspace();
  });

  function draftNote(item: CatalogItemRecord): string {
    return favoritesStore.drafts[item.id]?.note ?? favoriteForItem(item.id)?.note ?? '';
  }

  function draftTags(item: CatalogItemRecord): string {
    return favoritesStore.drafts[item.id]?.tagsText ?? favoriteForItem(item.id)?.tags.join(', ') ?? '';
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
        <span>Workstream</span>
        <strong>{favoritesStore.favorites.workstreamIds.join(', ')}</strong>
      </article>
    </section>

    <section class="catalog-list" aria-label="Catalog favorite candidates">
      {#if favoritesStore.catalog.items.length === 0}
        <div class="empty-row">No catalog items available.</div>
      {:else}
        {#each favoritesStore.catalog.items as item (item.id)}
          <article class="catalog-row">
            <div class="item-main">
              <div class="title-row">
                <h3>{item.name}</h3>
                <StatusBadge status={favoriteForItem(item.id) ? 'ok' : 'manualOnly'} />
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
                <input
                  value={draftNote(item)}
                  placeholder="Short local note"
                  oninput={(event) => setFavoriteDraft(item.id, { note: event.currentTarget.value })}
                />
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
                  <Bookmark size={16} aria-hidden="true" />
                  Favorite
                </button>
                {#if favoriteForItem(item.id)}
                  <button type="button" onclick={() => removeFavorite(favoriteForItem(item.id)!)} disabled={favoritesStore.saving}>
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
      {#if favoritesStore.favorites.favorites.length === 0}
        <div class="empty-inline">No favorites saved.</div>
      {:else}
        <div class="chips">
          {#each favoritesStore.favorites.favorites as favorite (favorite.item.id)}
            <code>{favorite.item.name} · {favorite.tags.join(', ') || 'untagged'}</code>
          {/each}
        </div>
      {/if}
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
  .panel-title,
  .chips {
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

  .panel-heading p,
  .item-main p,
  .meta-row,
  .empty-row,
  .empty-inline {
    color: var(--color-muted);
    font-size: 12px;
  }

  .summary-grid {
    display: grid;
    grid-template-columns: repeat(4, minmax(120px, 1fr));
    gap: 12px;
  }

  .summary-grid article,
  .catalog-row,
  .favorite-list,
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

  input {
    min-height: 34px;
    min-width: 0;
    padding: 0 10px;
    border: 1px solid var(--color-border);
    border-radius: 6px;
    background: #ffffff;
    color: var(--color-text);
    font: inherit;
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

  .chips {
    flex-wrap: wrap;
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
    .catalog-row {
      grid-template-columns: 1fr;
    }
  }
</style>
