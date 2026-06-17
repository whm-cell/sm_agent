<script lang="ts">
  import {
    Bookmark,
    Database,
    FileText,
    Info,
    PlayCircle,
    Plus,
    RefreshCw,
    Save,
    Search,
    ShieldCheck,
    Sparkles,
    Tags,
    Trash2,
    X
  } from '@lucide/svelte';
  import { onMount } from 'svelte';
  import StatusBadge from '$lib/components/StatusBadge.svelte';
  import {
    favoriteDraftForItem,
    favoriteForItem,
    favoritesStore,
    loadFavorites,
    removeFavorite,
    saveFavorite,
    setFavoriteDraft
  } from '$lib/stores/favorites.svelte';
  import { loadSettings, settingsStore } from '$lib/stores/settings.svelte';
  import {
    catalogItemTypeLabel,
    catalogViewItems,
    closeCatalogDetail,
    createSource,
    generateAiExplanation,
    loadAiExplainMaterial,
    loadCatalogDetail,
    loadSources,
    removeSource,
    saveSource,
    searchCatalog,
    seedDefaultSources,
    setSearchDraft,
    setSourceDraft,
    sourceAllowsNetwork,
    sourceKindLabel,
    sourcesStore,
    syncSource,
    updateCreateKind
  } from '$lib/stores/sources.svelte';
  import type { AiProviderBoundaryState, CatalogItemType, SourceKind } from '$lib/types/ipc';
  import type { CatalogSortKey } from '$lib/stores/sources.svelte';

  const sourceKinds: SourceKind[] = [
    'customJsonCatalog',
    'localSkillDirectory',
    'officialRegistry',
    'gitHubRepository'
  ];
  const catalogItemTypes: Array<'' | CatalogItemType> = ['', 'mcpServer', 'agentSkill'];
  const favoriteFilters: Array<'' | 'favorited' | 'notFavorited'> = ['', 'favorited', 'notFavorited'];
  const sortKeys: CatalogSortKey[] = ['name', 'source', 'type', 'updatedAt'];
  const catalogItems = $derived(catalogViewItems());

  onMount(() => {
    void loadSources();
    void searchCatalog();
    void loadFavorites();
    void loadSettings();
  });

  function handleWindowKeydown(event: KeyboardEvent): void {
    if (event.key === 'Escape' && sourcesStore.detail) {
      closeCatalogDetail();
    }
  }

  function favoriteFilterLabel(filter: '' | 'favorited' | 'notFavorited'): string {
    switch (filter) {
      case '':
        return 'All favorites';
      case 'favorited':
        return 'Favorited';
      case 'notFavorited':
        return 'Not favorited';
    }
  }

  function sortLabel(sortKey: CatalogSortKey): string {
    switch (sortKey) {
      case 'name':
        return 'Name';
      case 'source':
        return 'Source';
      case 'type':
        return 'Type';
      case 'updatedAt':
        return 'Updated';
    }
  }

  function draftNote(itemId: string): string {
    return favoriteDraftForItem(itemId).note;
  }

  function draftTags(itemId: string): string {
    return favoriteDraftForItem(itemId).tagsText;
  }

  function detailSummaryLabel(itemType: CatalogItemType): string {
    return itemType === 'agentSkill' ? 'Skill Summary' : 'Capability Summary';
  }

  function providerGateLabel(): string {
    if (!settingsStore.state || !settingsStore.providerStatus) {
      return 'Loading provider gate';
    }
    if (!settingsStore.state.settings.aiExplainEnabled) {
      return 'AI explain disabled';
    }
    if (!settingsStore.state.settings.networkEnabled) {
      return 'Network disabled';
    }
    if (!settingsStore.providerStatus.key.configured) {
      return 'Provider key missing';
    }
    return sourcesStore.source === 'tauri' ? 'Real provider ready' : 'Fake provider preview ready';
  }

  function providerGateDetail(): string {
    if (!settingsStore.state || !settingsStore.providerStatus) {
      return 'Settings and provider key status are still loading.';
    }
    if (!settingsStore.state.settings.aiExplainEnabled) {
      return 'Enable AI explain in Settings before saving explanations.';
    }
    if (!settingsStore.state.settings.networkEnabled) {
      return 'Enable Network in Settings before provider calls are allowed.';
    }
    if (!settingsStore.providerStatus.key.configured) {
      return 'Save a provider key source in Settings before provider calls are allowed.';
    }
    return sourcesStore.source === 'tauri'
      ? `Calls ${settingsStore.providerStatus.activeProfile.vendor} through ${settingsStore.providerStatus.activeProfile.id}; raw provider payload is mapped before storage.`
      : 'Browser preview uses a local fake provider adapter and never sends an external request.';
  }

  function providerGateReady(): boolean {
    return (
      settingsStore.state?.settings.aiExplainEnabled === true &&
      settingsStore.state?.settings.networkEnabled === true &&
      settingsStore.providerStatus?.key.configured === true
    );
  }

  function providerModeLabel(): string {
    return sourcesStore.source === 'tauri' ? 'Generate provider explanation' : 'Generate fake provider explanation';
  }

  function materialProviderState(): AiProviderBoundaryState | 'unknown' {
    return sourcesStore.aiMaterial?.provider.state ?? 'unknown';
  }
</script>

<svelte:window onkeydown={handleWindowKeydown} />

<section class="sources-panel" aria-label="Sources">
  <div class="panel-heading">
    <div>
      <h2>Sources</h2>
      <p>{sourcesStore.source === 'tauri' ? 'Tauri command boundary' : 'Browser preview fallback'}</p>
    </div>
    <div class="heading-actions">
      <button type="button" onclick={() => loadSources()} disabled={sourcesStore.loading || sourcesStore.saving}>
        <RefreshCw size={16} aria-hidden="true" />
        Reload
      </button>
      <button type="button" onclick={() => seedDefaultSources()} disabled={sourcesStore.saving}>
        <Database size={16} aria-hidden="true" />
        Seed defaults
      </button>
    </div>
  </div>

  {#if sourcesStore.loading && !sourcesStore.state}
    <div class="panel">Loading sources...</div>
  {:else if sourcesStore.error}
    <div class="error-panel" role="alert">
      <strong>{sourcesStore.error.code}</strong>
      <p>{sourcesStore.error.message}</p>
    </div>
  {/if}

  {#if favoritesStore.error}
    <div class="error-panel" role="alert">
      <strong>{favoritesStore.error.code}</strong>
      <p>{favoritesStore.error.message}</p>
    </div>
  {/if}

  {#if sourcesStore.state}
    <section class="summary-grid" aria-label="Source summary">
      <article>
        <span>Total</span>
        <strong>{sourcesStore.state.summary.total}</strong>
      </article>
      <article>
        <span>Enabled</span>
        <strong>{sourcesStore.state.summary.enabled}</strong>
      </article>
      <article>
        <span>Network allowed</span>
        <strong>{sourcesStore.state.summary.networkAllowed}</strong>
      </article>
      <article>
        <span>Local only</span>
        <strong>{sourcesStore.state.summary.localOnly}</strong>
      </article>
    </section>

    <section class="create-panel" aria-label="Create source">
      <div class="panel-title">
        <Plus size={16} aria-hidden="true" />
        <h3>Add Source</h3>
      </div>

      <div class="create-grid">
        <label>
          <span>Label</span>
          <input bind:value={sourcesStore.createDraft.label} placeholder="Team catalog" />
        </label>

        <label>
          <span>Kind</span>
          <select
            value={sourcesStore.createDraft.kind}
            onchange={(event) => updateCreateKind(event.currentTarget.value as SourceKind)}
          >
            {#each sourceKinds as kind}
              <option value={kind}>{sourceKindLabel(kind)}</option>
            {/each}
          </select>
        </label>

        <label>
          <span>Location</span>
          <input bind:value={sourcesStore.createDraft.location} placeholder="https://example.test/catalog.json" />
        </label>

        <label class="inline-control">
          <input bind:checked={sourcesStore.createDraft.enabled} type="checkbox" />
          <span>Enabled</span>
        </label>

        <label class="inline-control">
          <input
            bind:checked={sourcesStore.createDraft.networkAllowed}
            disabled={!sourceAllowsNetwork(sourcesStore.createDraft.kind)}
            type="checkbox"
          />
          <span>Network allowed</span>
        </label>
      </div>

      <div class="actions">
        <button class="primary" type="button" onclick={() => createSource()} disabled={sourcesStore.saving}>
          <Plus size={16} aria-hidden="true" />
          Add
        </button>
      </div>
    </section>

    <section class="source-list" aria-label="Configured sources">
      {#if sourcesStore.state.sources.length === 0}
        <div class="empty-row">No sources configured.</div>
      {:else}
        {#each sourcesStore.state.sources as source (source.id)}
          <article class="source-row">
            <div class="source-main">
              <input
                aria-label={`Label for ${source.label}`}
                value={sourcesStore.edits[source.id]?.label ?? source.label}
                oninput={(event) => setSourceDraft(source.id, { label: event.currentTarget.value })}
              />
              <div class="source-meta">
                <code>{sourceKindLabel(source.kind)}</code>
                <StatusBadge status={source.enabled ? 'ok' : 'manualOnly'} />
                <span>{source.configuration.status}</span>
              </div>
              <p>{source.configuration.locationDisplay ?? 'No display location configured'}</p>
            </div>

            <div class="source-controls">
              <label class="inline-control">
                <input
                  checked={sourcesStore.edits[source.id]?.enabled ?? source.enabled}
                  type="checkbox"
                  onchange={(event) => setSourceDraft(source.id, { enabled: event.currentTarget.checked })}
                />
                <span>Enabled</span>
              </label>
              <label class="inline-control">
                <input
                  checked={sourcesStore.edits[source.id]?.networkAllowed ?? source.networkAllowed}
                  disabled={!sourceAllowsNetwork(source.kind)}
                  type="checkbox"
                  onchange={(event) => setSourceDraft(source.id, { networkAllowed: event.currentTarget.checked })}
                />
                <span>Network</span>
              </label>
              <button type="button" onclick={() => saveSource(source)} disabled={sourcesStore.saving}>
                <Save size={16} aria-hidden="true" />
                Save
              </button>
              <button
                type="button"
                onclick={() => syncSource(source)}
                disabled={!source.enabled || sourcesStore.syncingSourceId === source.id || sourcesStore.saving}
              >
                <PlayCircle size={16} aria-hidden="true" />
                Sync
              </button>
              {#if sourceAllowsNetwork(source.kind)}
                <button
                  type="button"
                  onclick={() => syncSource(source, { forceRefresh: true })}
                  disabled={!source.enabled || sourcesStore.syncingSourceId === source.id || sourcesStore.saving}
                >
                  <RefreshCw size={16} aria-hidden="true" />
                  Refresh
                </button>
              {/if}
              <button type="button" onclick={() => removeSource(source)} disabled={sourcesStore.saving}>
                <Trash2 size={16} aria-hidden="true" />
                Delete
              </button>
            </div>
          </article>
        {/each}
      {/if}
    </section>

    <section class="search-panel" aria-label="Catalog search">
      <div class="panel-title">
        <Search size={16} aria-hidden="true" />
        <h3>Catalog Search</h3>
      </div>

      <div class="search-grid">
        <label>
          <span>Query</span>
          <input
            value={sourcesStore.searchDraft.query}
            placeholder="filesystem"
            oninput={(event) => setSearchDraft({ query: event.currentTarget.value })}
          />
        </label>

        <label>
          <span>Type</span>
          <select
            value={sourcesStore.searchDraft.itemType}
            onchange={(event) => setSearchDraft({ itemType: event.currentTarget.value as '' | CatalogItemType })}
          >
            {#each catalogItemTypes as itemType}
              <option value={itemType}>{catalogItemTypeLabel(itemType)}</option>
            {/each}
          </select>
        </label>

        <label>
          <span>Source</span>
          <select
            value={sourcesStore.searchDraft.sourceId}
            onchange={(event) => setSearchDraft({ sourceId: event.currentTarget.value })}
          >
            <option value="">All sources</option>
            {#each sourcesStore.state.sources as source (source.id)}
              <option value={source.id}>{source.label}</option>
            {/each}
          </select>
        </label>

        <button
          class="primary search-action"
          type="button"
          onclick={() => searchCatalog()}
          disabled={sourcesStore.searching}
        >
          <Search size={16} aria-hidden="true" />
          Search
        </button>
      </div>

      <div class="view-grid" aria-label="Catalog view controls">
        <label>
          <span>Source kind</span>
          <select
            value={sourcesStore.searchDraft.sourceKind}
            onchange={(event) => setSearchDraft({ sourceKind: event.currentTarget.value as '' | SourceKind })}
          >
            <option value="">All kinds</option>
            {#each sourceKinds as kind}
              <option value={kind}>{sourceKindLabel(kind)}</option>
            {/each}
          </select>
        </label>

        <label>
          <span>Favorites</span>
          <select
            value={sourcesStore.searchDraft.favoriteFilter}
            onchange={(event) =>
              setSearchDraft({ favoriteFilter: event.currentTarget.value as '' | 'favorited' | 'notFavorited' })}
          >
            {#each favoriteFilters as filter}
              <option value={filter}>{favoriteFilterLabel(filter)}</option>
            {/each}
          </select>
        </label>

        <label>
          <span>Metadata key</span>
          <input
            value={sourcesStore.searchDraft.metadataKey}
            placeholder="capability"
            oninput={(event) => setSearchDraft({ metadataKey: event.currentTarget.value })}
          />
        </label>

        <label>
          <span>Sort</span>
          <select
            value={sourcesStore.searchDraft.sortBy}
            onchange={(event) => setSearchDraft({ sortBy: event.currentTarget.value as CatalogSortKey })}
          >
            {#each sortKeys as sortKey}
              <option value={sortKey}>{sortLabel(sortKey)}</option>
            {/each}
          </select>
        </label>
      </div>

      {#if sourcesStore.syncState}
        <div class="sync-summary" aria-label="Last sync summary">
          <span>{sourceKindLabel(sourcesStore.syncState.sourceKind)}</span>
          <strong>{sourcesStore.syncState.summary.itemsIndexed}</strong>
          <span>{sourcesStore.syncState.summary.message}</span>
        </div>
      {/if}
    </section>

    <div class="catalog-workspace">
      <section class="catalog-results" aria-label="Catalog search results">
        {#if sourcesStore.catalog}
          <div class="result-summary" aria-label="Catalog result count">
            <span>Showing</span>
            <strong>{catalogItems.length}</strong>
            <span>of {sourcesStore.catalog.items.length}</span>
          </div>
        {/if}
        {#if sourcesStore.searching && !sourcesStore.catalog}
          <div class="empty-row">Loading catalog...</div>
        {:else if !sourcesStore.catalog || sourcesStore.catalog.items.length === 0}
          <div class="empty-row">No catalog items available.</div>
        {:else if catalogItems.length === 0}
          <div class="empty-row">No catalog items match the current view filters.</div>
        {:else}
          {#each catalogItems as item (item.id)}
            {@const favorite = favoriteForItem(item.id)}
            <article class:selected={sourcesStore.detail?.item.id === item.id} class="catalog-row">
              <div class="catalog-main">
                <div class="catalog-title">
                  <h3>{item.name}</h3>
                  <StatusBadge status={favorite ? 'ok' : item.itemType === 'agentSkill' ? 'ok' : 'manualOnly'} />
                </div>
                <p>{item.summary}</p>
                <div class="catalog-meta">
                  <code>{item.itemType}</code>
                  <span>{item.sourceLabel}</span>
                  <span>{item.metadata.keys.join(', ') || 'metadata'}</span>
                </div>
              </div>

              <div class="catalog-actions">
                <button
                  type="button"
                  onclick={() => loadCatalogDetail(item.id)}
                  disabled={sourcesStore.detailLoading}
                >
                  <Info size={16} aria-hidden="true" />
                  Details
                </button>
                {#if favorite}
                  <button type="button" onclick={() => removeFavorite(favorite)} disabled={favoritesStore.saving}>
                    <Trash2 size={16} aria-hidden="true" />
                    Remove
                  </button>
                {:else}
                  <button type="button" onclick={() => saveFavorite(item.id)} disabled={favoritesStore.saving}>
                    <Bookmark size={16} aria-hidden="true" />
                    Favorite
                  </button>
                {/if}
              </div>
            </article>
          {/each}
        {/if}
      </section>

      {#if sourcesStore.detailLoading || sourcesStore.detail}
        <aside class="detail-panel" aria-label="Catalog detail">
          {#if sourcesStore.detailLoading}
            <div class="empty-inline">Loading detail...</div>
          {:else if sourcesStore.detail}
            {@const detail = sourcesStore.detail.item}
            {@const favorite = favoriteForItem(detail.id)}
            <div class="detail-heading">
              <div>
                <span>{catalogItemTypeLabel(detail.itemType)}</span>
                <h3>{detail.name}</h3>
              </div>
              <button type="button" aria-label="Close detail" onclick={() => closeCatalogDetail()}>
                <X size={16} aria-hidden="true" />
              </button>
            </div>

            <section class="detail-section" aria-label={detailSummaryLabel(detail.itemType)}>
              <div class="panel-title">
                <FileText size={16} aria-hidden="true" />
                <h4>{detailSummaryLabel(detail.itemType)}</h4>
              </div>
              <p>{detail.summary || 'No cached summary available.'}</p>
            </section>

            <section class="detail-section" aria-label="Capabilities">
              <div class="panel-title">
                <Tags size={16} aria-hidden="true" />
                <h4>Capabilities</h4>
              </div>
              {#if detail.metadata.capabilities.length > 0}
                <div class="detail-chips">
                  {#each detail.metadata.capabilities as capability}
                    <span>{capability}</span>
                  {/each}
                </div>
              {:else}
                <p>No capability metadata cached.</p>
              {/if}
            </section>

            <section class="detail-section" aria-label="Source provenance">
              <div class="panel-title">
                <Database size={16} aria-hidden="true" />
                <h4>Provenance</h4>
              </div>
              <dl class="detail-list">
                <div>
                  <dt>Source</dt>
                  <dd>{detail.sourceLabel}</dd>
                </div>
                <div>
                  <dt>Item ID</dt>
                  <dd><code>{detail.id}</code></dd>
                </div>
                <div>
                  <dt>Updated</dt>
                  <dd>{detail.updatedAt}</dd>
                </div>
                {#each detail.metadata.provenance as fact}
                  <div>
                    <dt>{fact.label}</dt>
                    <dd>{fact.value}</dd>
                  </div>
                {/each}
              </dl>
            </section>

            <section class="detail-section" aria-label="Metadata keys">
              <div class="panel-title">
                <Info size={16} aria-hidden="true" />
                <h4>Metadata Keys</h4>
              </div>
              {#if detail.metadata.keys.length > 0}
                <div class="detail-chips">
                  {#each detail.metadata.keys as key}
                    <code>{key}</code>
                  {/each}
                </div>
              {:else}
                <p>No metadata keys cached.</p>
              {/if}
            </section>

            <section class="detail-section" aria-label="Safety boundary">
              <div class="panel-title">
                <ShieldCheck size={16} aria-hidden="true" />
                <h4>Safety Boundary</h4>
              </div>
              <ul class="safety-list">
                {#each detail.metadata.safety as boundary}
                  <li>{boundary}</li>
                {/each}
              </ul>
            </section>

            <section class="detail-section" aria-label="AI explain material">
              <div class="panel-title">
                <Sparkles size={16} aria-hidden="true" />
                <h4>AI Material</h4>
              </div>
              <div class="detail-actions">
                <button
                  type="button"
                  onclick={() => loadAiExplainMaterial(detail.id)}
                  disabled={sourcesStore.aiMaterialLoading}
                >
                  <Sparkles size={16} aria-hidden="true" />
                  Preview material
                </button>
                <button
                  type="button"
                  onclick={() => generateAiExplanation(detail.id)}
                  disabled={sourcesStore.aiExplainLoading}
                >
                  <Sparkles size={16} aria-hidden="true" />
                  Generate local explanation
                </button>
                <button
                  type="button"
                  onclick={() => generateAiExplanation(detail.id, { allowProviderCall: true })}
                  disabled={sourcesStore.aiExplainLoading || !providerGateReady()}
                >
                  <Sparkles size={16} aria-hidden="true" />
                  {providerModeLabel()}
                </button>
              </div>

              <div class="provider-gate-panel" aria-label="Provider gate status">
                <div>
                  <strong>{providerGateLabel()}</strong>
                  <p>{providerGateDetail()}</p>
                </div>
                <dl class="detail-list">
                  <div>
                    <dt>Material state</dt>
                    <dd>{materialProviderState()}</dd>
                  </div>
                  <div>
                    <dt>Key source</dt>
                    <dd>{settingsStore.providerStatus?.key.sourceToken ?? 'loading'}</dd>
                  </div>
                  <div>
                    <dt>Last side effect</dt>
                    <dd>{sourcesStore.aiExplainSideEffect ?? 'none'}</dd>
                  </div>
                </dl>
              </div>

              {#if sourcesStore.aiExplainLoading}
                <p>Saving AI explanation...</p>
              {:else if sourcesStore.aiExplanation?.explanation && sourcesStore.aiExplanation.item.id === detail.id}
                {@const explanation = sourcesStore.aiExplanation.explanation}
                <div class="ai-explanation-card" aria-label="Latest AI explanation">
                  <strong>{explanation.riskLevel} risk</strong>
                  <p>{explanation.summary}</p>
                  <dl class="detail-list">
                    <div>
                      <dt>Provider ref</dt>
                      <dd>{explanation.providerRef}</dd>
                    </div>
                    <div>
                      <dt>Updated</dt>
                      <dd>{explanation.updatedAt}</dd>
                    </div>
                    <div>
                      <dt>Safety</dt>
                      <dd>{explanation.report.safetySummary}</dd>
                    </div>
                    <div>
                      <dt>Operations</dt>
                      <dd>{explanation.report.operationsSummary}</dd>
                    </div>
                  </dl>
                </div>
              {/if}

              {#if sourcesStore.aiMaterialLoading}
                <p>Loading safe material...</p>
              {:else if sourcesStore.aiMaterial && sourcesStore.aiMaterial.item.id === detail.id}
                <dl class="detail-list">
                  <div>
                    <dt>Provider</dt>
                    <dd>{sourcesStore.aiMaterial.provider.state}</dd>
                  </div>
                  <div>
                    <dt>Policy</dt>
                    <dd>{sourcesStore.aiMaterial.redaction.policy}</dd>
                  </div>
                  <div>
                    <dt>Material role</dt>
                    <dd>{sourcesStore.aiMaterial.promptBoundary.untrustedMaterialRole}</dd>
                  </div>
                </dl>

                {#if sourcesStore.aiMaterial.riskHints.length > 0}
                  <div class="ai-risk-list" aria-label="AI risk hints">
                    {#each sourcesStore.aiMaterial.riskHints as hint}
                      <div>
                        <strong>{hint.level}</strong>
                        <span>{hint.category}</span>
                        <p>{hint.message}</p>
                      </div>
                    {/each}
                  </div>
                {/if}

                <div class="ai-material-sections" aria-label="AI material sections">
                  {#each sourcesStore.aiMaterial.material as section}
                    <div>
                      <strong>{section.title}</strong>
                      <span>{section.trust}{section.untrusted ? ' · untrusted data' : ''}</span>
                      <dl class="detail-list">
                        {#each section.facts.slice(0, 4) as fact}
                          <div>
                            <dt>{fact.label}</dt>
                            <dd>{fact.value}</dd>
                          </div>
                        {/each}
                      </dl>
                    </div>
                  {/each}
                </div>
              {:else}
                <p>Preview builds local redacted material first; provider calls require the gate above.</p>
              {/if}
            </section>

            <div class="favorite-editor" aria-label="Favorite metadata editor">
              <div class="panel-title">
                <Save size={16} aria-hidden="true" />
                <h4>Favorite Metadata</h4>
              </div>

              <label>
                <span>Note</span>
                <textarea
                  value={draftNote(detail.id)}
                  maxlength="240"
                  rows="3"
                  placeholder="Short local note"
                  oninput={(event) => setFavoriteDraft(detail.id, { note: event.currentTarget.value })}
                ></textarea>
              </label>

              <label>
                <span>Tags</span>
                <input
                  value={draftTags(detail.id)}
                  placeholder="sample, review"
                  oninput={(event) => setFavoriteDraft(detail.id, { tagsText: event.currentTarget.value })}
                />
              </label>

              <div class="detail-actions">
                <button type="button" onclick={() => saveFavorite(detail.id)} disabled={favoritesStore.saving}>
                  {#if favorite}
                    <Save size={16} aria-hidden="true" />
                    Save metadata
                  {:else}
                    <Bookmark size={16} aria-hidden="true" />
                    Save favorite
                  {/if}
                </button>
                {#if favorite}
                  <button type="button" onclick={() => removeFavorite(favorite)} disabled={favoritesStore.saving}>
                    <Trash2 size={16} aria-hidden="true" />
                    Remove favorite
                  </button>
                {/if}
              </div>
            </div>
          {/if}
        </aside>
      {/if}
    </div>
  {/if}
</section>

<style>
  .sources-panel {
    display: grid;
    gap: 12px;
  }

  .panel-heading,
  .heading-actions,
  .source-controls,
  .actions,
  .panel-title,
  .catalog-title,
  .catalog-actions,
  .catalog-meta,
  .detail-actions,
  .detail-heading,
  .result-summary,
  .sync-summary {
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
  h4,
  p {
    margin: 0;
  }

  h2 {
    color: var(--color-text);
    font-size: 18px;
    font-weight: 700;
  }

  .panel-heading p,
  .source-main p,
  .catalog-main p,
  .detail-panel p,
  .detail-heading span,
  .detail-list,
  .empty-inline,
  .catalog-meta,
  .empty-row {
    color: var(--color-muted);
    font-size: 12px;
  }

  .summary-grid {
    display: grid;
    grid-template-columns: repeat(4, minmax(120px, 1fr));
    gap: 12px;
  }

  .summary-grid article,
  .create-panel,
  .source-row,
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
  label span,
  .source-meta span {
    color: var(--color-muted);
    font-size: 12px;
  }

  .summary-grid strong {
    color: var(--color-text);
    font-size: 16px;
  }

  .create-panel {
    display: grid;
    gap: 12px;
    padding: 16px;
  }

  .panel-title h3,
  .panel-title h4 {
    color: var(--color-text);
    font-size: 14px;
    font-weight: 700;
  }

  .panel-title h4 {
    font-size: 13px;
  }

  .create-grid {
    display: grid;
    grid-template-columns: minmax(160px, 0.8fr) minmax(180px, 0.8fr) minmax(240px, 1.2fr) repeat(2, minmax(120px, 0.5fr));
    gap: 12px;
  }

  .search-panel {
    display: grid;
    gap: 12px;
    padding: 16px;
    border: 1px solid var(--color-border);
    border-radius: 8px;
    background: var(--color-surface);
  }

  .search-grid {
    display: grid;
    grid-template-columns: minmax(220px, 1fr) minmax(150px, 0.45fr) minmax(190px, 0.65fr) auto;
    gap: 12px;
    align-items: end;
  }

  .view-grid {
    display: grid;
    grid-template-columns: minmax(180px, 0.8fr) minmax(150px, 0.65fr) minmax(180px, 0.8fr) minmax(150px, 0.55fr);
    gap: 12px;
    align-items: end;
  }

  .search-action {
    min-width: 112px;
  }

  label {
    display: grid;
    gap: 8px;
    color: var(--color-text);
    font-size: 13px;
  }

  .inline-control {
    display: inline-flex;
    align-items: center;
    align-self: end;
    gap: 8px;
    min-height: 34px;
  }

  input,
  select,
  textarea {
    min-height: 34px;
    min-width: 0;
    border: 1px solid var(--color-border);
    border-radius: 6px;
    background: #ffffff;
    color: var(--color-text);
    font: inherit;
  }

  input:not([type='checkbox']),
  select,
  textarea {
    padding: 0 10px;
  }

  textarea {
    min-height: 72px;
    padding-top: 8px;
    padding-bottom: 8px;
    resize: vertical;
  }

  input[type='checkbox'] {
    width: 18px;
    min-height: 18px;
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

  button:disabled,
  input:disabled {
    cursor: default;
    opacity: 0.6;
  }

  .primary {
    border-color: rgba(9, 105, 218, 0.4);
    background: #0969da;
    color: #ffffff;
  }

  .source-list {
    display: grid;
    gap: 8px;
  }

  .catalog-results {
    display: grid;
    gap: 8px;
  }

  .result-summary {
    min-height: 34px;
    padding: 8px 10px;
    border: 1px solid var(--color-border);
    border-radius: 6px;
    background: #f6f8fa;
    color: var(--color-muted);
    font-size: 12px;
  }

  .result-summary strong {
    color: var(--color-text);
  }

  .source-row {
    display: grid;
    grid-template-columns: minmax(280px, 1fr) auto;
    gap: 12px;
    padding: 14px;
  }

  .source-main {
    display: grid;
    gap: 8px;
    min-width: 0;
  }

  .catalog-row {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto;
    gap: 12px;
    padding: 14px;
    border: 1px solid var(--color-border);
    border-radius: 8px;
    background: var(--color-surface);
  }

  .catalog-row.selected {
    border-color: rgba(9, 105, 218, 0.4);
    box-shadow: inset 3px 0 0 #0969da;
  }

  .catalog-main {
    display: grid;
    gap: 8px;
    min-width: 0;
  }

  .catalog-title {
    justify-content: space-between;
  }

  .catalog-meta {
    flex-wrap: wrap;
  }

  .catalog-workspace {
    display: grid;
    grid-template-columns: minmax(0, 1fr) minmax(280px, 0.42fr);
    gap: 12px;
    align-items: start;
  }

  .catalog-actions {
    justify-content: flex-end;
    flex-wrap: wrap;
  }

  .detail-panel {
    position: sticky;
    top: 12px;
    display: grid;
    gap: 14px;
    min-width: 0;
    padding: 16px;
    border: 1px solid var(--color-border);
    border-radius: 8px;
    background: var(--color-surface);
  }

  .detail-section {
    display: grid;
    gap: 10px;
    min-width: 0;
    padding-bottom: 12px;
    border-bottom: 1px solid var(--color-border);
  }

  .detail-section p {
    overflow-wrap: anywhere;
    line-height: 1.45;
  }

  .detail-heading {
    justify-content: space-between;
    align-items: flex-start;
  }

  .detail-heading h3 {
    margin-top: 4px;
  }

  .detail-list {
    display: grid;
    gap: 10px;
  }

  .detail-list div {
    display: grid;
    gap: 4px;
  }

  .detail-list dt {
    color: var(--color-muted);
    font-size: 11px;
    font-weight: 700;
    text-transform: uppercase;
  }

  .detail-list dd {
    min-width: 0;
    margin: 0;
    overflow-wrap: anywhere;
    color: var(--color-text);
  }

  .detail-chips {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
    min-width: 0;
  }

  .detail-chips span {
    max-width: 100%;
    padding: 5px 8px;
    border: 1px solid rgba(9, 105, 218, 0.25);
    border-radius: 6px;
    background: rgba(9, 105, 218, 0.06);
    color: var(--color-text);
    font-size: 12px;
    overflow-wrap: anywhere;
  }

  .safety-list {
    display: grid;
    gap: 8px;
    margin: 0;
    padding-left: 18px;
    color: var(--color-muted);
    font-size: 12px;
    line-height: 1.45;
  }

  .safety-list li {
    overflow-wrap: anywhere;
  }

  .ai-explanation-card,
  .provider-gate-panel,
  .ai-risk-list,
  .ai-material-sections {
    display: grid;
    gap: 8px;
    min-width: 0;
  }

  .ai-explanation-card,
  .provider-gate-panel,
  .ai-risk-list > div,
  .ai-material-sections > div {
    display: grid;
    gap: 6px;
    min-width: 0;
    padding: 10px;
    border: 1px solid var(--color-border);
    border-radius: 6px;
    background: #f6f8fa;
  }

  .ai-explanation-card strong,
  .provider-gate-panel strong,
  .ai-risk-list strong,
  .ai-material-sections strong {
    color: var(--color-text);
    font-size: 12px;
    text-transform: uppercase;
  }

  .ai-risk-list span,
  .ai-material-sections span {
    min-width: 0;
    color: var(--color-muted);
    font-size: 12px;
    overflow-wrap: anywhere;
  }

  .detail-actions {
    justify-content: flex-start;
    flex-wrap: wrap;
  }

  .favorite-editor {
    display: grid;
    gap: 10px;
    padding-top: 12px;
    border-top: 1px solid var(--color-border);
  }

  .favorite-editor h4 {
    color: var(--color-text);
    font-size: 13px;
    font-weight: 700;
  }

  .sync-summary {
    min-height: 36px;
    padding: 8px 10px;
    border: 1px solid rgba(26, 127, 55, 0.25);
    border-radius: 6px;
    background: rgba(26, 127, 55, 0.06);
    color: var(--color-muted);
    font-size: 12px;
  }

  .sync-summary strong {
    color: var(--color-success);
  }

  .source-meta {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px;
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

  .source-controls {
    justify-content: flex-end;
    flex-wrap: wrap;
  }

  .actions {
    justify-content: flex-end;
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
    .create-grid,
    .source-row,
    .catalog-workspace {
      grid-template-columns: 1fr;
    }

    .detail-panel {
      position: static;
    }

    .summary-grid {
      grid-template-columns: repeat(2, minmax(120px, 1fr));
    }

    .source-controls {
      justify-content: flex-start;
    }
  }

  @media (max-width: 900px) {
    .panel-heading,
    .heading-actions {
      align-items: flex-start;
      flex-wrap: wrap;
    }

    .create-grid,
    .search-grid,
    .view-grid {
      grid-template-columns: repeat(2, minmax(0, 1fr));
    }

    .search-action {
      min-width: 0;
    }
  }

  @media (max-width: 560px) {
    .summary-grid,
    .create-grid,
    .search-grid,
    .view-grid {
      grid-template-columns: 1fr;
    }

    .heading-actions,
    .source-controls,
    .actions {
      width: 100%;
    }

    .heading-actions button,
    .source-controls button,
    .actions button,
    .catalog-actions button,
    .detail-actions button,
    .search-action {
      width: 100%;
    }

    .catalog-row {
      grid-template-columns: 1fr;
    }

    .catalog-actions {
      justify-content: flex-start;
    }
  }
</style>
