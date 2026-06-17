<script lang="ts">
  import { Activity, Database, GitCompare, HeartPulse, Layers, ShieldAlert, Sparkles, Star } from '@lucide/svelte';
  import { t } from '$lib/i18n/i18n.svelte';
  import { dashboardUnavailableLabel, dashboardUnavailableMessage } from '$lib/i18n/labels';
  import type { DashboardSummary } from '$lib/types/ipc';

  let { summary }: { summary: DashboardSummary } = $props();

  const cache = $derived(summary.cache);
  const latestActivityTime = $derived(
    cache.activity.latestTimestamp
      ? new Date(cache.activity.latestTimestamp).toLocaleTimeString()
      : t('dashboard.none')
  );
  const sourceConfigText = $derived(
    `${cache.sources.configured} ${t('dashboard.configured')} · ${cache.sources.missing} ${t('dashboard.missing')} · ${cache.sources.corrupt} ${t('dashboard.corrupt')}`
  );
  const healthText = $derived(
    `${cache.health.ok} ${t('status.ok')} · ${cache.health.broken} ${t('dashboard.broken')} · ${cache.health.authRequired} ${t('dashboard.authRequired')} · ${cache.health.unknown} ${t('dashboard.unknown')}`
  );
  const versionText = $derived(
    `${cache.versions.current} ${t('dashboard.current')} · ${cache.versions.outdated} ${t('dashboard.outdated')} · ${cache.versions.unknown} ${t('dashboard.unknown')}`
  );
  const aiExplanationText = $derived(
    `${cache.aiExplanations.high} ${t('dashboard.high')} · ${cache.aiExplanations.medium} ${t('dashboard.medium')} · ${cache.aiExplanations.low} ${t('dashboard.low')} · ${cache.aiExplanations.unknown} ${t('dashboard.unknown')}`
  );
</script>

<section class="dashboard-panel" aria-label={t('dashboard.aria')}>
  <section class="metric-grid" aria-label={t('dashboard.cacheMetrics')}>
    <article>
      <div class="metric-title">
        <Database size={18} aria-hidden="true" />
        <span>{t('dashboard.sources')}</span>
      </div>
      <strong>{cache.sources.total}</strong>
      <p>{cache.sources.enabled} {t('dashboard.enabled')} · {cache.sources.localOnly} {t('dashboard.local')} · {cache.sources.networkAllowed} {t('dashboard.network')}</p>
    </article>

    <article>
      <div class="metric-title">
        <Layers size={18} aria-hidden="true" />
        <span>{t('dashboard.catalog')}</span>
      </div>
      <strong>{cache.catalog.total}</strong>
      <p>{cache.catalog.mcpServers} {t('dashboard.mcp')} · {cache.catalog.agentSkills} {t('dashboard.skills')} · {cache.catalog.metadataKeys} {t('dashboard.keys')}</p>
    </article>

    <article>
      <div class="metric-title">
        <Star size={18} aria-hidden="true" />
        <span>{t('dashboard.favorites')}</span>
      </div>
      <strong>{cache.favorites.total}</strong>
      <p>{cache.favorites.tagged} {t('dashboard.tagged')} · {cache.favorites.coveragePercent}% {t('dashboard.coverage')}</p>
    </article>

    <article>
      <div class="metric-title">
        <Activity size={18} aria-hidden="true" />
        <span>{t('activity.title')}</span>
      </div>
      <strong>{cache.activity.totalLoaded}</strong>
      <p>{cache.activity.latestEventType ?? t('dashboard.noEvents')} · {latestActivityTime}</p>
    </article>

    <article>
      <div class="metric-title">
        <HeartPulse size={18} aria-hidden="true" />
        <span>{t('dashboard.health')}</span>
      </div>
      <strong>{cache.health.total}</strong>
      <p>{healthText}</p>
    </article>

    <article>
      <div class="metric-title">
        <GitCompare size={18} aria-hidden="true" />
        <span>{t('dashboard.versions')}</span>
      </div>
      <strong>{cache.versions.total}</strong>
      <p>{versionText}</p>
    </article>

    <article>
      <div class="metric-title">
        <Sparkles size={18} aria-hidden="true" />
        <span>{t('dashboard.aiExplanations')}</span>
      </div>
      <strong>{cache.aiExplanations.total}</strong>
      <p>{aiExplanationText}</p>
    </article>
  </section>

  <section class="detail-grid" aria-label={t('dashboard.aria')}>
    <article>
      <h2>{t('dashboard.localCache')}</h2>
      <dl>
        <div>
          <dt>{t('dashboard.sourceConfig')}</dt>
          <dd>{sourceConfigText}</dd>
        </div>
        <div>
          <dt>{t('dashboard.generated')}</dt>
          <dd>{new Date(summary.generatedAt).toLocaleTimeString()}</dd>
        </div>
        <div>
          <dt>{t('dashboard.commandSurface')}</dt>
          <dd>{summary.commandGroups.length} {t('dashboard.typedGroups')}</dd>
        </div>
      </dl>
    </article>

    <article>
      <h2>{t('dashboard.jobBoundary')}</h2>
      <div class="deferred-list">
        {#each cache.unavailable as item}
          <div>
            <ShieldAlert size={16} aria-hidden="true" />
            <span>{dashboardUnavailableLabel(item.id, item.label)}</span>
            <p>{dashboardUnavailableMessage(item.id, item.message)}</p>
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
