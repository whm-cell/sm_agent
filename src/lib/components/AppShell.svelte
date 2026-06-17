<script lang="ts">
  import { Command, RefreshCw, ShieldCheck } from '@lucide/svelte';
  import ActivityDrawer from '$lib/components/ActivityDrawer.svelte';
  import DashboardPanel from '$lib/components/DashboardPanel.svelte';
  import EmptyState from '$lib/components/EmptyState.svelte';
  import FavoritesPanel from '$lib/components/FavoritesPanel.svelte';
  import HealthPanel from '$lib/components/HealthPanel.svelte';
  import SettingsPanel from '$lib/components/SettingsPanel.svelte';
  import SidebarNav from '$lib/components/SidebarNav.svelte';
  import SourcesPanel from '$lib/components/SourcesPanel.svelte';
  import { activityStore, loadActivity } from '$lib/stores/activity.svelte';
  import { dashboardState, loadDashboardSummary } from '$lib/stores/dashboard.svelte';

  let activeId = $state('dashboard');
  let activityExpanded = $state(true);

  $effect(() => {
    void loadDashboardSummary();
    void loadActivity();
  });

  const selectedItem = $derived(
    dashboardState.summary?.navigation.find((item) => item.id === activeId) ??
      dashboardState.summary?.navigation[0]
  );
</script>

<svelte:head>
  <title>MCP Skills Browser</title>
</svelte:head>

<div class="app-shell">
  <SidebarNav {activeId} onSelect={(id) => (activeId = id)} />

  <main>
    <header class="topbar">
      <div>
        <h1>{dashboardState.summary?.productName ?? 'MCP Skills Browser'}</h1>
        <p>
          {dashboardState.summary?.stage ?? 'STAGE-00'} · {dashboardState.source === 'tauri' ? 'Tauri command boundary' : 'Browser preview fallback'}
        </p>
      </div>

      <div class="toolbar" aria-label="Dashboard toolbar">
        <button type="button" aria-label="Open command palette placeholder" title="Command palette placeholder">
          <Command size={16} aria-hidden="true" />
          <kbd>Cmd K</kbd>
        </button>
        <button type="button" aria-label="Reload dashboard summary" title="Reload dashboard summary" onclick={() => loadDashboardSummary()}>
          <RefreshCw size={16} aria-hidden="true" />
        </button>
      </div>
    </header>

    <section class="content">
      {#if dashboardState.loading && !dashboardState.summary}
        <div class="panel">Loading dashboard boundary...</div>
      {:else if dashboardState.error}
        <div class="error-panel" role="alert">
          <strong>{dashboardState.error.code}</strong>
          <p>{dashboardState.error.message}</p>
        </div>
      {:else if dashboardState.summary}
        <section class="summary-grid" aria-label="Stage summary">
          <article>
            <span>Requirement</span>
            <strong>{dashboardState.summary.requirementIds.join(', ')}</strong>
          </article>
          <article>
            <span>Workstream</span>
            <strong>{dashboardState.summary.workstreamIds.join(', ')}</strong>
          </article>
          <article>
            <span>Command groups</span>
            <strong>{dashboardState.summary.commandGroups.length}</strong>
          </article>
          <article>
            <span>Generated</span>
            <strong>{new Date(dashboardState.summary.generatedAt).toLocaleTimeString()}</strong>
          </article>
        </section>

        <section class="boundary-panel" aria-label="Security boundaries">
          <div class="panel-title">
            <ShieldCheck size={16} aria-hidden="true" />
            <h2>Security Boundary</h2>
          </div>
          <ul>
            {#each dashboardState.summary.securityBoundaries as boundary}
              <li>{boundary}</li>
            {/each}
          </ul>
        </section>

        <section
          class="workspace-grid"
          class:single-pane={activeId === 'dashboard' ||
            activeId === 'settings' ||
            activeId === 'discover' ||
            activeId === 'favorites' ||
            activeId === 'health'}
          aria-label="Navigation workspace"
        >
          {#if activeId === 'dashboard'}
            <DashboardPanel summary={dashboardState.summary} />
          {:else if activeId === 'settings'}
            <SettingsPanel />
          {:else if activeId === 'discover'}
            <SourcesPanel />
          {:else if activeId === 'favorites'}
            <FavoritesPanel />
          {:else if activeId === 'health'}
            <HealthPanel />
          {:else if selectedItem}
            <EmptyState item={selectedItem} />
          {/if}

          {#if activeId !== 'dashboard' && activeId !== 'settings' && activeId !== 'discover' && activeId !== 'favorites' && activeId !== 'health'}
            <section class="command-groups" aria-label="Typed command groups">
              <div class="panel-title">
                <Command size={16} aria-hidden="true" />
                <h2>Typed Command Groups</h2>
              </div>
              <div class="chips">
                {#each dashboardState.summary.commandGroups as group}
                  <code>{group}</code>
                {/each}
              </div>
            </section>
          {/if}
        </section>
      {/if}
    </section>

    <ActivityDrawer
      activity={activityStore.activity.length > 0 ? activityStore.activity : (dashboardState.summary?.activity ?? [])}
      expanded={activityExpanded}
      onToggle={() => (activityExpanded = !activityExpanded)}
    />
  </main>
</div>

<style>
  :global(*) {
    box-sizing: border-box;
  }

  :global(:root) {
    --color-background: #f4f6f4;
    --color-surface: #ffffff;
    --color-border: #d8dee4;
    --color-text: #1f2328;
    --color-muted: #59636e;
    --color-accent: #0969da;
    --color-danger: #cf222e;
    --color-warning: #9a6700;
    --color-success: #1a7f37;
    --font-mono: ui-monospace, SFMono-Regular, Menlo, Monaco, Consolas, "Liberation Mono", monospace;
    color: var(--color-text);
    background: var(--color-background);
    font-family: Inter, ui-sans-serif, system-ui, -apple-system, BlinkMacSystemFont, "Segoe UI", sans-serif;
    font-size: 14px;
    letter-spacing: 0;
  }

  :global(html),
  :global(body) {
    max-width: 100%;
    overflow-x: hidden;
  }

  :global(body) {
    min-width: 0;
    min-height: 100vh;
    margin: 0;
    background: var(--color-background);
  }

  .app-shell {
    display: flex;
    width: 100%;
    min-width: 0;
    min-height: 100vh;
    background: var(--color-background);
  }

  main {
    display: grid;
    grid-template-rows: 64px minmax(0, 1fr) auto;
    min-width: 0;
    width: 100%;
  }

  .topbar {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 16px;
    padding: 0 20px;
    border-bottom: 1px solid var(--color-border);
    background: var(--color-surface);
  }

  h1,
  h2,
  p {
    margin: 0;
  }

  h1 {
    font-size: 18px;
    font-weight: 700;
    letter-spacing: 0;
  }

  .topbar p {
    margin-top: 4px;
    color: var(--color-muted);
    font-size: 12px;
  }

  .toolbar {
    display: flex;
    gap: 8px;
  }

  .toolbar button {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 8px;
    min-width: 36px;
    height: 34px;
    padding: 0 10px;
    border: 1px solid var(--color-border);
    border-radius: 6px;
    background: var(--color-surface);
    color: var(--color-text);
    font: inherit;
    cursor: pointer;
  }

  .toolbar button:hover {
    border-color: rgba(9, 105, 218, 0.4);
    color: var(--color-accent);
  }

  kbd {
    font-family: var(--font-mono);
    font-size: 11px;
  }

  .content {
    width: 100%;
    max-width: 100%;
    min-height: 0;
    overflow: auto;
    padding: 20px;
  }

  .summary-grid {
    display: grid;
    grid-template-columns: repeat(4, minmax(140px, 1fr));
    gap: 12px;
  }

  .summary-grid article,
  .boundary-panel,
  .command-groups,
  .panel,
  .error-panel {
    min-width: 0;
    border: 1px solid var(--color-border);
    border-radius: 8px;
    background: var(--color-surface);
  }

  .summary-grid article {
    display: grid;
    gap: 6px;
    min-height: 76px;
    padding: 14px;
  }

  .summary-grid span {
    color: var(--color-muted);
    font-size: 12px;
  }

  .summary-grid strong {
    display: block;
    min-width: 0;
    max-width: 100%;
    overflow-wrap: anywhere;
    word-break: break-word;
    white-space: normal;
    color: var(--color-text);
    font-size: 15px;
  }

  .boundary-panel,
  .command-groups {
    display: grid;
    gap: 12px;
    margin-top: 12px;
    padding: 16px;
  }

  .panel-title {
    display: flex;
    align-items: center;
    gap: 8px;
    color: var(--color-text);
  }

  .panel-title h2 {
    font-size: 14px;
    font-weight: 700;
  }

  ul {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 8px 16px;
    margin: 0;
    padding-left: 18px;
    color: var(--color-muted);
    font-size: 13px;
  }

  li {
    min-width: 0;
    overflow-wrap: anywhere;
  }

  .workspace-grid {
    display: grid;
    grid-template-columns: minmax(280px, 0.9fr) minmax(340px, 1.1fr);
    gap: 12px;
    margin-top: 12px;
  }

  .single-pane {
    grid-template-columns: 1fr;
  }

  .chips {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }

  code {
    padding: 5px 8px;
    border: 1px solid var(--color-border);
    border-radius: 6px;
    background: #f6f8fa;
    color: var(--color-text);
    font-family: var(--font-mono);
    font-size: 12px;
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

  .error-panel p {
    margin-top: 6px;
    color: var(--color-text);
  }

  @media (max-width: 1100px) {
    .summary-grid {
      grid-template-columns: repeat(2, minmax(140px, 1fr));
    }

    .workspace-grid,
    ul {
      grid-template-columns: 1fr;
    }
  }

  @media (max-width: 720px) {
    .app-shell {
      flex-direction: column;
    }

    main {
      grid-template-rows: auto minmax(0, 1fr) auto;
    }

    .topbar {
      align-items: flex-start;
      flex-wrap: wrap;
      padding: 12px;
    }

    .topbar > div:first-child {
      min-width: 0;
    }

    .toolbar {
      flex-wrap: wrap;
      width: 100%;
    }

    .content {
      padding: 12px;
    }

    .summary-grid {
      grid-template-columns: 1fr;
    }
  }
</style>
