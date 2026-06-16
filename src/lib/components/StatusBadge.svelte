<script lang="ts">
  import type { StageStatus } from '$lib/types/ipc';

  const statusLabel: Record<StageStatus, string> = {
    ok: 'OK',
    unknown: 'Unknown',
    manualOnly: 'Manual only',
    unsupported: 'Unsupported'
  };

  let { status }: { status: StageStatus } = $props();
</script>

<span class:ok={status === 'ok'} class:unknown={status === 'unknown'} class:manual={status === 'manualOnly'} class:unsupported={status === 'unsupported'}>
  {statusLabel[status]}
</span>

<style>
  span {
    display: inline-flex;
    align-items: center;
    min-height: 22px;
    padding: 0 8px;
    border: 1px solid var(--color-border);
    border-radius: 999px;
    color: var(--color-muted);
    font-size: 12px;
    line-height: 1;
    white-space: nowrap;
  }

  .ok {
    border-color: rgba(26, 127, 55, 0.32);
    background: rgba(26, 127, 55, 0.08);
    color: var(--color-success);
  }

  .unknown {
    border-color: rgba(84, 98, 111, 0.32);
    background: rgba(84, 98, 111, 0.08);
  }

  .manual {
    border-color: rgba(154, 103, 0, 0.32);
    background: rgba(154, 103, 0, 0.08);
    color: var(--color-warning);
  }

  .unsupported {
    border-color: rgba(207, 34, 46, 0.3);
    background: rgba(207, 34, 46, 0.08);
    color: var(--color-danger);
  }
</style>
