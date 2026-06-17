<script lang="ts">
  import { Activity, Database, GitCompare, HeartPulse, Layers, ShieldAlert, Sparkles, Star } from '@lucide/svelte';
  import type { DashboardSummary } from '$lib/types/ipc';

  let { summary }: { summary: DashboardSummary } = $props();

  const cache = $derived(summary.cache);
  const latestActivityTime = $derived(
    cache.activity.latestTimestamp
      ? new Date(cache.activity.latestTimestamp).toLocaleTimeString()
      : 'None'
  );
  const sourceConfigText = $derived(
    `${cache.sources.configured} configured · ${cache.sources.missing} missing · ${cache.sources.corrupt} corrupt`
  );
  const healthText = $derived(
    `${cache.health.ok} ok · ${cache.health.broken} broken · ${cache.health.authRequired} auth · ${cache.health.unknown} unknown`
  );
  const versionText = $derived(
    `${cache.versions.current} current · ${cache.versions.outdated} outdated · ${cache.versions.unknown} unknown`
  );
  const aiExplanationText = $derived(
    `${cache.aiExplanations.high} high · ${cache.aiExplanations.medium} medium · ${cache.aiExplanations.low} low · ${cache.aiExplanations.unknown} unknown`
  );
</script>

<section class="dashboard-panel" aria-label="Dashboard local cache summary">
  <section class="metric-grid" aria-label="Local cache metrics">
    <article>
      <div class="metric-title">
        <Database size={18} aria-hidden="true" />
        <span>Sources</span>
      </div>
      <strong>{cache.sources.total}</strong>
      <p>{cache.sources.enabled} enabled · {cache.sources.localOnly} local · {cache.sources.networkAllowed} network</p>
    </article>

    <article>
      <div class="metric-title">
        <Layers size={18} aria-hidden="true" />
        <span>Catalog</span>
      </div>
      <strong>{cache.catalog.total}</strong>
      <p>{cache.catalog.mcpServers} MCP · {cache.catalog.agentSkills} skills · {cache.catalog.metadataKeys} keys</p>
    </article>

    <article>
      <div class="metric-title">
        <Star size={18} aria-hidden="true" />
        <span>Favorites</span>
      </div>
      <strong>{cache.favorites.total}</strong>
      <p>{cache.favorites.tagged} tagged · {cache.favorites.coveragePercent}% coverage</p>
    </article>

    <article>
      <div class="metric-title">
        <Activity size={18} aria-hidden="true" />
        <span>Activity</span>
      </div>
      <strong>{cache.activity.totalLoaded}</strong>
      <p>{cache.activity.latestEventType ?? 'No events'} · {latestActivityTime}</p>
    </article>

    <article>
      <div class="metric-title">
        <HeartPulse size={18} aria-hidden="true" />
        <span>Health</span>
      </div>
      <strong>{cache.health.total}</strong>
      <p>{healthText}</p>
    </article>

    <article>
      <div class="metric-title">
        <GitCompare size={18} aria-hidden="true" />
        <span>Versions</span>
      </div>
      <strong>{cache.versions.total}</strong>
      <p>{versionText}</p>
    </article>

    <article>
      <div class="metric-title">
        <Sparkles size={18} aria-hidden="true" />
        <span>AI Explanations</span>
      </div>
      <strong>{cache.aiExplanations.total}</strong>
      <p>{aiExplanationText}</p>
    </article>
  </section>

  <section class="detail-grid" aria-label="Dashboard readiness">
    <article>
      <h2>Local Cache</h2>
      <dl>
        <div>
          <dt>Source config</dt>
          <dd>{sourceConfigText}</dd>
        </div>
        <div>
          <dt>Generated</dt>
          <dd>{new Date(summary.generatedAt).toLocaleTimeString()}</dd>
        </div>
        <div>
          <dt>Command surface</dt>
          <dd>{summary.commandGroups.length} typed groups</dd>
        </div>
      </dl>
    </article>

    <article>
      <h2>Job Boundary</h2>
      <div class="deferred-list">
        {#each cache.unavailable as item}
          <div>
            <ShieldAlert size={16} aria-hidden="true" />
            <span>{item.label}</span>
            <p>{item.message}</p>
          </div>
        {/each}
      </div>
    </article>
  </section>
</section>

<style>
  .dashboard-panel {
    display: grid;
    gap: 12px;
    min-width: 0;
  }

  .metric-grid,
  .detail-grid {
    display: grid;
    gap: 12px;
  }

  .metric-grid {
    grid-template-columns: repeat(3, minmax(160px, 1fr));
  }

  .detail-grid {
    grid-template-columns: minmax(0, 1fr) minmax(0, 1fr);
  }

  article {
    min-width: 0;
    border: 1px solid var(--color-border);
    border-radius: 8px;
    background: var(--color-surface);
  }

  .metric-grid article {
    display: grid;
    gap: 8px;
    min-height: 128px;
    padding: 16px;
  }

  .metric-title {
    display: flex;
    align-items: center;
    gap: 8px;
    color: var(--color-muted);
    font-size: 12px;
    font-weight: 700;
    text-transform: uppercase;
  }

  strong {
    color: var(--color-text);
    font-size: 30px;
    line-height: 1;
  }

  p {
    min-width: 0;
    margin: 0;
    color: var(--color-muted);
    font-size: 12px;
    line-height: 1.45;
    overflow-wrap: anywhere;
  }

  .detail-grid article {
    display: grid;
    gap: 14px;
    padding: 16px;
  }

  h2 {
    margin: 0;
    color: var(--color-text);
    font-size: 14px;
  }

  dl {
    display: grid;
    gap: 10px;
    margin: 0;
  }

  dl div {
    display: grid;
    grid-template-columns: 120px minmax(0, 1fr);
    gap: 12px;
    align-items: baseline;
  }

  dt,
  dd {
    min-width: 0;
    margin: 0;
    overflow-wrap: anywhere;
    font-size: 13px;
  }

  dt {
    color: var(--color-muted);
  }

  dd {
    color: var(--color-text);
    font-weight: 600;
  }

  .deferred-list {
    display: grid;
    gap: 10px;
  }

  .deferred-list div {
    display: grid;
    grid-template-columns: 18px minmax(0, 1fr);
    gap: 6px 8px;
    color: var(--color-warning);
  }

  .deferred-list span {
    color: var(--color-text);
    font-size: 13px;
    font-weight: 700;
  }

  .deferred-list p {
    grid-column: 2;
  }

  @media (max-width: 1180px) {
    .metric-grid {
      grid-template-columns: repeat(2, minmax(160px, 1fr));
    }
  }

  @media (max-width: 760px) {
    .metric-grid,
    .detail-grid {
      grid-template-columns: 1fr;
    }

    dl div {
      grid-template-columns: 1fr;
      gap: 2px;
    }
  }
</style>
