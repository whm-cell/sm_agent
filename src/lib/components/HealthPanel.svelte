<script lang="ts">
  import {
    Activity,
    HeartPulse,
    History,
    ListTree,
    PlayCircle,
    RefreshCw,
    Square,
    Tags
  } from '@lucide/svelte';
  import { onMount } from 'svelte';
  import { catalogList, catalogSeedSamples } from '$lib/api/commands';
  import { t } from '$lib/i18n/i18n.svelte';
  import {
    activityMessageLabel,
    appErrorMessage,
    catalogItemTypeLabel,
    healthStatusLabel,
    jobEventTypeLabel,
    jobStatusLabel,
    versionStatusLabel
  } from '$lib/i18n/labels';
  import {
    runHealthCheck,
    runHealthCheckMany,
    runVersionCheck,
    runVersionCheckMany,
    cancelJob,
    loadJobHistory,
    jobsState
  } from '$lib/stores/jobs.svelte';
  import { loadActivity, loadActivityJob } from '$lib/stores/activity.svelte';
  import { loadDashboardSummary } from '$lib/stores/dashboard.svelte';
  import type { AppError, CatalogState } from '$lib/types/ipc';

  let catalog = $state<CatalogState>();
  let loadingCatalog = $state(false);
  let error = $state<AppError>();

  const itemIds = $derived(catalog?.items.map((item) => item.id) ?? []);
  const canRun = $derived(itemIds.length > 0 && !jobsState.loading);
  const liveEvents = $derived(jobsState.streamEvents);
  const historyItem = $derived(
    catalog?.items.find((item) => item.id === jobsState.history?.itemId)
  );

  onMount(() => {
    void refreshCatalog();
  });

  async function refreshCatalog(): Promise<void> {
    loadingCatalog = true;
    error = undefined;

    try {
      const response = await catalogList();
      catalog = response.data;
    } catch (caught) {
      error = normalizeAppError(caught);
    } finally {
      loadingCatalog = false;
    }
  }

  async function seedSamples(): Promise<void> {
    loadingCatalog = true;
    error = undefined;

    try {
      const response = await catalogSeedSamples();
      catalog = response.data;
      await refreshAfterJob();
    } catch (caught) {
      error = normalizeAppError(caught);
    } finally {
      loadingCatalog = false;
    }
  }

  async function runAllHealth(): Promise<void> {
    await runHealthCheckMany(itemIds);
    await refreshAfterJob();
  }

  async function runAllVersions(): Promise<void> {
    await runVersionCheckMany(itemIds);
    await refreshAfterJob();
  }

  async function runOneHealth(itemId: string): Promise<void> {
    await runHealthCheck(itemId);
    await refreshAfterJob();
    await loadJobHistory(itemId);
  }

  async function runOneVersion(itemId: string): Promise<void> {
    await runVersionCheck(itemId);
    await refreshAfterJob();
    await loadJobHistory(itemId);
  }

  async function refreshAfterJob(): Promise<void> {
    await Promise.all([loadDashboardSummary(), loadActivity()]);
    if (jobsState.historyItemId) {
      await loadJobHistory(jobsState.historyItemId);
    }
  }

  async function showHistory(itemId: string): Promise<void> {
    await loadJobHistory(itemId);
  }

  function normalizeAppError(caught: unknown): AppError {
    if (typeof caught === 'object' && caught !== null && 'code' in caught && 'message' in caught) {
      return caught as AppError;
    }

    return {
      code: 'CATALOG_COMMAND_FAILED',
      message: 'The catalog command failed before returning a typed error.',
      retryable: true
    };
  }
</script>

<section class="health-panel" aria-label={t('health.aria')}>
  <div class="panel-toolbar">
    <button type="button" onclick={refreshCatalog} disabled={loadingCatalog} title={t('health.refreshCatalog')}>
      <RefreshCw size={16} aria-hidden="true" />
    </button>
    <button type="button" onclick={seedSamples} disabled={loadingCatalog || jobsState.loading}>
      <Tags size={16} aria-hidden="true" />
      <span>{t('health.seedSamples')}</span>
    </button>
    <button type="button" onclick={runAllHealth} disabled={!canRun}>
      <HeartPulse size={16} aria-hidden="true" />
      <span>{t('health.runHealth')}</span>
    </button>
    <button type="button" onclick={runAllVersions} disabled={!canRun}>
      <PlayCircle size={16} aria-hidden="true" />
      <span>{t('health.runVersions')}</span>
    </button>
    <button
      type="button"
      onclick={() => jobsState.activeJobId && cancelJob(jobsState.activeJobId)}
      disabled={!jobsState.loading || !jobsState.activeJobId || jobsState.cancelling}
      title={t('health.cancelRunningJob')}
    >
      <Square size={14} aria-hidden="true" />
      <span>{jobsState.cancelling ? t('health.cancelling') : t('health.cancel')}</span>
    </button>
  </div>

  {#if error || jobsState.error}
    <div class="error-panel" role="alert">
      <strong>{(error ?? jobsState.error)?.code}</strong>
      <p>{appErrorMessage(error ?? jobsState.error)}</p>
    </div>
  {/if}

  <section class="job-grid">
    <article>
      <div class="panel-title">
        <HeartPulse size={16} aria-hidden="true" />
        <h2>{t('health.catalogJobs')}</h2>
      </div>
      <div class="item-list">
        {#each catalog?.items ?? [] as item}
          <div class="item-row">
            <div>
              <strong>{item.name}</strong>
              <span>{item.sourceLabel} · {catalogItemTypeLabel(item.itemType)}</span>
            </div>
            <div class="row-actions">
              <button type="button" onclick={() => runOneHealth(item.id)} disabled={jobsState.loading} title={t('health.runHealth')}>
                <HeartPulse size={15} aria-hidden="true" />
              </button>
              <button type="button" onclick={() => runOneVersion(item.id)} disabled={jobsState.loading} title={t('health.runVersions')}>
                <PlayCircle size={15} aria-hidden="true" />
              </button>
              <button
                type="button"
                onclick={() => showHistory(item.id)}
                disabled={jobsState.historyLoading}
                title={t('health.showItemHistory')}
              >
                <History size={15} aria-hidden="true" />
              </button>
            </div>
          </div>
        {:else}
          <p class="empty">{t('health.noCachedCatalogItems')}</p>
        {/each}
      </div>
    </article>

    <article>
      <div class="panel-title">
        <Activity size={16} aria-hidden="true" />
        <h2>{t('health.lastJob')}</h2>
      </div>
      {#if jobsState.loading && liveEvents.length > 0}
        <div class="last-job-header">
          <span>{jobsState.activeJobId}</span>
          <strong>{t('health.streaming')}</strong>
        </div>
        <div class="event-list">
          {#each liveEvents as event}
            <div>
              <span>{jobEventTypeLabel(event.eventType)}</span>
              <p>{activityMessageLabel(event.message)}</p>
            </div>
          {/each}
        </div>
      {:else if jobsState.lastRun}
        <div class="last-job-header">
          <span>{jobsState.lastRun.job.id}</span>
          <button
            type="button"
            onclick={() => jobsState.lastRun && loadActivityJob(jobsState.lastRun.job.id)}
            title={t('health.openJobDetail')}
          >
            <ListTree size={15} aria-hidden="true" />
            <span>{t('health.detail')}</span>
          </button>
        </div>
        <dl>
          <div>
            <dt>{t('health.status')}</dt>
            <dd>{jobStatusLabel(jobsState.lastRun.job.status)}</dd>
          </div>
          <div>
            <dt>{t('health.items')}</dt>
            <dd>{jobsState.lastRun.summary.succeeded}/{jobsState.lastRun.summary.totalItems}</dd>
          </div>
          <div>
            <dt>{t('health.unknown')}</dt>
            <dd>{jobsState.lastRun.summary.unknown}</dd>
          </div>
          <div>
            <dt>{t('health.events')}</dt>
            <dd>{jobsState.lastRun.events.length}</dd>
          </div>
          <div>
            <dt>{t('health.concurrency')}</dt>
            <dd>{jobsState.lastRun.summary.scheduler.maxConcurrency}</dd>
          </div>
          <div>
            <dt>{t('health.batches')}</dt>
            <dd>{jobsState.lastRun.summary.scheduler.scheduledBatches}</dd>
          </div>
        </dl>
        <div class="event-list">
          {#each jobsState.lastRun.events as event}
            <div>
              <span>{jobEventTypeLabel(event.eventType)}</span>
              <p>{activityMessageLabel(event.message)}</p>
            </div>
          {/each}
        </div>
      {:else}
        <p class="empty">{t('health.noJobTranscript')}</p>
      {/if}
    </article>

    <article>
      <div class="panel-title">
        <History size={16} aria-hidden="true" />
        <h2>{t('health.itemHistory')}</h2>
      </div>
      {#if jobsState.historyLoading}
        <p class="empty">{t('health.loadingItemHistory')}</p>
      {:else if jobsState.history}
        <div class="history-header">
          <strong>{historyItem?.name ?? jobsState.history.itemId}</strong>
          <span>{jobsState.history.healthResults.length} {t('health.health')} · {jobsState.history.versionResults.length} {t('health.version')}</span>
        </div>

        <div class="history-section">
          <h3>{t('health.health')}</h3>
          {#each jobsState.history.healthResults as result}
            <div class="history-row">
              <span>{healthStatusLabel(result.status)}</span>
              <p>{activityMessageLabel(result.message)}</p>
              <time>{new Date(result.checkedAt).toLocaleString()}</time>
            </div>
          {:else}
            <p class="empty">{t('health.noHealthHistory')}</p>
          {/each}
        </div>

        <div class="history-section">
          <h3>{t('health.versions')}</h3>
          {#each jobsState.history.versionResults as result}
            <div class="history-row">
              <span>{versionStatusLabel(result.status)}</span>
              <p>{result.installedVersion || t('status.unknown')} → {result.latestVersion || t('status.unknown')}</p>
              <time>{new Date(result.checkedAt).toLocaleString()}</time>
            </div>
          {:else}
            <p class="empty">{t('health.noVersionHistory')}</p>
          {/each}
        </div>
      {:else}
        <p class="empty">{t('health.selectItem')}</p>
      {/if}
    </article>
  </section>
</section>

<style>
  .health-panel {
    display: grid;
    gap: 12px;
    min-width: 0;
  }

  .panel-toolbar {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }

  button {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 8px;
    min-height: 34px;
    padding: 0 10px;
    border: 1px solid var(--color-border);
    border-radius: 6px;
    background: var(--color-surface);
    color: var(--color-text);
    font: inherit;
    cursor: pointer;
  }

  button:disabled {
    cursor: not-allowed;
    opacity: 0.55;
  }

  .job-grid {
    display: grid;
    grid-template-columns: minmax(0, 1.25fr) minmax(280px, 0.75fr);
    gap: 12px;
  }

  article,
  .error-panel {
    min-width: 0;
    border: 1px solid var(--color-border);
    border-radius: 8px;
    background: var(--color-surface);
  }

  article,
  .error-panel {
    display: grid;
    gap: 12px;
    padding: 16px;
  }

  .panel-title {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  h2,
  p,
  dl,
  dd {
    margin: 0;
  }

  h2 {
    color: var(--color-text);
    font-size: 14px;
  }

  .item-list,
  .event-list,
  .history-section,
  dl,
  .last-job-header {
    display: grid;
    gap: 8px;
  }

  .last-job-header {
    grid-template-columns: minmax(0, 1fr) auto;
    align-items: center;
  }

  .last-job-header > span {
    min-width: 0;
    overflow-wrap: anywhere;
    color: var(--color-muted);
    font-family: var(--font-mono);
    font-size: 12px;
  }

  .last-job-header strong {
    color: var(--color-accent);
    font-size: 12px;
  }

  .history-header {
    display: grid;
    gap: 4px;
    min-width: 0;
  }

  .history-header strong {
    min-width: 0;
    overflow-wrap: anywhere;
    color: var(--color-text);
    font-size: 13px;
  }

  .history-header span {
    color: var(--color-muted);
    font-size: 12px;
  }

  .last-job-header button {
    min-height: 30px;
  }

  .item-row {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto;
    gap: 12px;
    align-items: center;
    min-width: 0;
    padding: 10px;
    border: 1px solid var(--color-border);
    border-radius: 6px;
  }

  .item-row strong,
  .item-row span,
  .event-list p,
  .history-row p,
  .history-row time {
    min-width: 0;
    overflow-wrap: anywhere;
  }

  .item-row strong {
    display: block;
    color: var(--color-text);
    font-size: 13px;
  }

  .item-row span,
  .empty,
  .event-list p,
  .history-row p,
  .history-row time,
  dt {
    color: var(--color-muted);
    font-size: 12px;
  }

  .row-actions {
    display: flex;
    gap: 6px;
  }

  .row-actions button {
    width: 32px;
    min-height: 32px;
    padding: 0;
  }

  dl div {
    display: grid;
    grid-template-columns: 84px minmax(0, 1fr);
    gap: 10px;
  }

  dd {
    color: var(--color-text);
    font-size: 13px;
    font-weight: 700;
  }

  .event-list div {
    display: grid;
    gap: 3px;
    padding: 8px 0;
    border-top: 1px solid var(--color-border);
  }

  .event-list span {
    color: var(--color-text);
    font-family: var(--font-mono);
    font-size: 11px;
    text-transform: uppercase;
  }

  .history-section {
    gap: 6px;
  }

  .history-section h3 {
    margin: 0;
    color: var(--color-text);
    font-size: 12px;
    text-transform: uppercase;
  }

  .history-row {
    display: grid;
    gap: 3px;
    padding: 8px 0;
    border-top: 1px solid var(--color-border);
  }

  .history-row span {
    width: max-content;
    max-width: 100%;
    padding: 2px 7px;
    border-radius: 999px;
    background: #f6f8fa;
    color: var(--color-text);
    font-family: var(--font-mono);
    font-size: 11px;
    text-transform: uppercase;
  }

  .error-panel {
    border-color: rgba(207, 34, 46, 0.3);
    background: rgba(207, 34, 46, 0.06);
    color: var(--color-danger);
  }

  @media (max-width: 900px) {
    .job-grid {
      grid-template-columns: 1fr;
    }

    .item-row {
      grid-template-columns: 1fr;
    }
  }
</style>
