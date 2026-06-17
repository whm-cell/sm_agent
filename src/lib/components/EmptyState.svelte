<script lang="ts">
  import StatusBadge from '$lib/components/StatusBadge.svelte';
  import { navigationLabel, navigationMessageLabel } from '$lib/i18n/labels';
  import type { NavigationSummary } from '$lib/types/ipc';

  let { item }: { item: NavigationSummary } = $props();
</script>

<section class="empty-state" aria-labelledby={`${item.id}-title`}>
  <div class="title-row">
    <h2 id={`${item.id}-title`}>{navigationLabel(item.id, item.label)}</h2>
    <StatusBadge status={item.status} />
  </div>
  <p>{navigationMessageLabel(item.id, item.message)}</p>
</section>

<style>
  .empty-state {
    display: grid;
    gap: 8px;
    min-height: 148px;
    padding: 16px;
    border: 1px solid var(--color-border);
    border-radius: 8px;
    background: var(--color-surface);
  }

  .title-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
  }

  h2 {
    margin: 0;
    color: var(--color-text);
    font-size: 17px;
    font-weight: 650;
    letter-spacing: 0;
  }

  p {
    margin: 0;
    color: var(--color-muted);
    font-size: 13px;
    line-height: 1.5;
  }
</style>
