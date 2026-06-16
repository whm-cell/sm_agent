<script lang="ts">
  import { ChevronDown, ChevronUp } from '@lucide/svelte';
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

<section class:expanded class="activity-drawer" aria-label="Activity drawer">
  <button class="drawer-toggle" type="button" onclick={onToggle} aria-expanded={expanded}>
    {#if expanded}
      <ChevronDown size={16} aria-hidden="true" />
    {:else}
      <ChevronUp size={16} aria-hidden="true" />
    {/if}
    <span>Activity</span>
    <strong>{activity.length}</strong>
  </button>

  {#if expanded}
    <div class="events">
      {#each activity as event}
        <article>
          <span>{event.eventType}</span>
          <p>{event.message}</p>
          <time datetime={event.timestamp}>{new Date(event.timestamp).toLocaleTimeString()}</time>
        </article>
      {/each}
    </div>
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

  article {
    display: grid;
    grid-template-columns: 96px minmax(0, 1fr) 88px;
    gap: 12px;
    align-items: center;
    min-height: 42px;
    padding: 0 16px;
    border-bottom: 1px solid var(--color-border);
    color: var(--color-muted);
    font-size: 12px;
  }

  article p {
    overflow: hidden;
    margin: 0;
    color: var(--color-text);
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  article span {
    font-family: var(--font-mono);
    text-transform: uppercase;
  }

  time {
    text-align: right;
  }
</style>
