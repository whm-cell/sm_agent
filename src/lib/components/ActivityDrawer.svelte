<script lang="ts">
  import { ChevronDown, ChevronUp, X } from '@lucide/svelte';
  import { t } from '$lib/i18n/i18n.svelte';
  import { activityMessageLabel, jobEventTypeLabel, jobStatusLabel, jobTypeLabel } from '$lib/i18n/labels';
  import { activityStore, clearActivityJob, loadActivityJob } from '$lib/stores/activity.svelte';
  import type { ActivitySummary } from '$lib/types/ipc';

  let {
    activity,
    expanded,
    onToggle
  }: {
    activity: ActivitySummary[];
    expanded: boolean;
    onToggle: () => void;
  } = $props();
</script>

<section class:expanded class="activity-drawer" aria-label={t('activity.aria')}>
  <button class="drawer-toggle" type="button" onclick={onToggle} aria-expanded={expanded}>
    {#if expanded}
      <ChevronDown size={16} aria-hidden="true" />
    {:else}
      <ChevronUp size={16} aria-hidden="true" />
    {/if}
    <span>{t('activity.title')}</span>
    <strong>{activity.length}</strong>
  </button>

  {#if expanded}
    <div class="events">
      {#each activity as event}
        <button
          type="button"
          class="event-row"
          class:selectable={Boolean(event.jobId)}
          disabled={!event.jobId}
          onclick={() => event.jobId && loadActivityJob(event.jobId)}
          title={event.jobId ? t('activity.openJobDetail') : jobEventTypeLabel(event.eventType)}
        >
          <span>{jobEventTypeLabel(event.eventType)}</span>
          <p>{activityMessageLabel(event.message)}</p>
          <time datetime={event.timestamp}>{new Date(event.timestamp).toLocaleTimeString()}</time>
        </button>
      {/each}
    </div>

    {#if activityStore.detailLoading}
      <div class="job-detail loading">{t('activity.loadingDetail')}</div>
    {:else if activityStore.selectedJob}
      <section class="job-detail" aria-label={t('activity.detailAria')}>
        <div class="detail-header">
          <div>
            <strong>{jobTypeLabel(activityStore.selectedJob.job.jobType)}</strong>
            <span>{activityStore.selectedJob.job.id}</span>
          </div>
          <button type="button" onclick={clearActivityJob} title={t('activity.closeDetail')}>
            <X size={15} aria-hidden="true" />
          </button>
        </div>

        <dl>
          <div>
            <dt>{t('activity.status')}</dt>
            <dd>{jobStatusLabel(activityStore.selectedJob.job.status)}</dd>
          </div>
          <div>
            <dt>{t('activity.items')}</dt>
            <dd>{activityStore.selectedJob.summary.succeeded}/{activityStore.selectedJob.summary.totalItems}</dd>
          </div>
          <div>
            <dt>{t('activity.events')}</dt>
            <dd>{activityStore.selectedJob.transcript.persistedEventCount}/{activityStore.selectedJob.transcript.eventCount}</dd>
          </div>
          <div>
            <dt>{t('activity.streaming')}</dt>
            <dd>{activityStore.selectedJob.transcript.streaming}</dd>
          </div>
          <div>
            <dt>{t('activity.concurrency')}</dt>
            <dd>{activityStore.selectedJob.summary.scheduler.maxConcurrency}</dd>
          </div>
          <div>
            <dt>{t('activity.batches')}</dt>
            <dd>{activityStore.selectedJob.summary.scheduler.scheduledBatches}</dd>
          </div>
        </dl>

        <div class="detail-events">
          {#each activityStore.selectedJob.events as event}
            <div>
              <span>{jobEventTypeLabel(event.eventType)}</span>
              <p>{activityMessageLabel(event.message)}</p>
            </div>
          {/each}
        </div>
      </section>
    {/if}
  {/if}
</section>

<style>
  .activity-drawer {
    border-top: 1px solid var(--color-border);
    background: var(--color-surface);
  }

  .drawer-toggle {
    display: grid;
    grid-template-columns: 18px 1fr auto;
    align-items: center;
    gap: 8px;
    width: 100%;
    height: 42px;
    padding: 0 16px;
    border: 0;
    background: transparent;
    color: var(--color-text);
    font: inherit;
    text-align: left;
    cursor: pointer;
  }

  .drawer-toggle strong {
    min-width: 26px;
    padding: 3px 7px;
    border: 1px solid var(--color-border);
    border-radius: 999px;
    color: var(--color-muted);
    font-size: 12px;
    text-align: center;
  }

  .events {
    display: grid;
    max-height: 170px;
    overflow: auto;
    border-top: 1px solid var(--color-border);
  }

  .event-row {
    display: grid;
    grid-template-columns: 96px minmax(0, 1fr) 88px;
    gap: 12px;
    align-items: center;
    min-height: 42px;
    padding: 0 16px;
    border: 0;
    border-bottom: 1px solid var(--color-border);
    background: transparent;
    color: var(--color-muted);
    font-size: 12px;
    font: inherit;
    text-align: left;
  }

  .event-row.selectable {
    cursor: pointer;
  }

  .event-row.selectable:hover {
    background: rgba(9, 105, 218, 0.04);
  }

  .event-row:disabled {
    cursor: default;
  }

  .event-row p {
    overflow: hidden;
    margin: 0;
    color: var(--color-text);
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .event-row span,
  .detail-events span {
    font-family: var(--font-mono);
    text-transform: uppercase;
  }

  time {
    text-align: right;
  }

  .job-detail {
    display: grid;
    gap: 12px;
    max-height: 260px;
    overflow: auto;
    padding: 14px 16px;
    border-top: 1px solid var(--color-border);
    background: #f8fafc;
  }

  .job-detail.loading {
    color: var(--color-muted);
    font-size: 12px;
  }

  .detail-header {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto;
    gap: 12px;
    align-items: center;
  }

  .detail-header strong,
  .detail-header span {
    display: block;
    min-width: 0;
    overflow-wrap: anywhere;
  }

  .detail-header strong {
    font-size: 13px;
  }

  .detail-header span,
  dt,
  .detail-events p {
    color: var(--color-muted);
    font-size: 12px;
  }

  .detail-header button {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 28px;
    height: 28px;
    border: 1px solid var(--color-border);
    border-radius: 6px;
    background: var(--color-surface);
    color: var(--color-text);
    cursor: pointer;
  }

  dl {
    display: grid;
    grid-template-columns: repeat(4, minmax(0, 1fr));
    gap: 8px;
    margin: 0;
  }

  dl div {
    display: grid;
    gap: 3px;
    min-width: 0;
  }

  dt,
  dd {
    margin: 0;
  }

  dd {
    overflow-wrap: anywhere;
    color: var(--color-text);
    font-size: 12px;
    font-weight: 700;
  }

  .detail-events {
    display: grid;
    gap: 6px;
  }

  .detail-events div {
    display: grid;
    gap: 3px;
    padding-top: 8px;
    border-top: 1px solid var(--color-border);
  }

  .detail-events p {
    margin: 0;
    overflow-wrap: anywhere;
  }

  .detail-events span {
    color: var(--color-text);
    font-size: 11px;
  }

  @media (max-width: 640px) {
    .event-row {
      grid-template-columns: minmax(0, 1fr);
      gap: 3px;
      padding: 8px 16px;
    }

    time {
      text-align: left;
    }

    dl {
      grid-template-columns: repeat(2, minmax(0, 1fr));
    }
  }
</style>
