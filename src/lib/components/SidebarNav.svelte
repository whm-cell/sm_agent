<script lang="ts">
  import {
    Activity,
    Gauge,
    HeartPulse,
    LayoutDashboard,
    Search,
    Settings,
    Star
  } from '@lucide/svelte';
  import { t } from '$lib/i18n/i18n.svelte';
  import type { MessageKey } from '$lib/i18n/messages';

  type NavItem = {
    id: string;
    labelKey: MessageKey;
    icon: typeof LayoutDashboard;
  };

  const navItems: NavItem[] = [
    { id: 'dashboard', labelKey: 'nav.dashboard', icon: LayoutDashboard },
    { id: 'discover', labelKey: 'nav.discover', icon: Search },
    { id: 'favorites', labelKey: 'nav.favorites', icon: Star },
    { id: 'health', labelKey: 'nav.health', icon: HeartPulse },
    { id: 'activity', labelKey: 'nav.activity', icon: Activity },
    { id: 'settings', labelKey: 'nav.settings', icon: Settings }
  ];

  let { activeId, onSelect }: { activeId: string; onSelect: (id: string) => void } = $props();
</script>

<aside class="sidebar" aria-label={t('nav.aria')}>
  <div class="brand">
    <Gauge size={18} aria-hidden="true" />
    <div>
      <strong>MCP Skills</strong>
      <span>Browser</span>
    </div>
  </div>

  <nav>
    {#each navItems as item}
      {@const Icon = item.icon}
      <button class:active={activeId === item.id} type="button" onclick={() => onSelect(item.id)}>
        <Icon size={16} aria-hidden="true" />
        <span>{t(item.labelKey)}</span>
      </button>
    {/each}
  </nav>
</aside>

<style>
  .sidebar {
    display: flex;
    flex-direction: column;
    width: 236px;
    min-width: 236px;
    border-right: 1px solid var(--color-border);
    background: #f8faf8;
  }

  .brand {
    display: flex;
    align-items: center;
    gap: 10px;
    height: 64px;
    padding: 0 16px;
    border-bottom: 1px solid var(--color-border);
    color: var(--color-text);
  }

  .brand div {
    display: grid;
    gap: 1px;
  }

  .brand strong {
    font-size: 14px;
    font-weight: 700;
    letter-spacing: 0;
  }

  .brand span {
    color: var(--color-muted);
    font-size: 12px;
  }

  nav {
    display: grid;
    gap: 4px;
    padding: 12px 8px;
  }

  button {
    display: grid;
    grid-template-columns: 18px minmax(0, 1fr);
    align-items: center;
    gap: 10px;
    min-height: 36px;
    padding: 0 10px;
    border: 1px solid transparent;
    border-radius: 6px;
    background: transparent;
    color: var(--color-muted);
    font: inherit;
    text-align: left;
    cursor: pointer;
  }

  button:hover {
    background: var(--color-surface);
    color: var(--color-text);
  }

  button:focus-visible {
    outline: 2px solid rgba(9, 105, 218, 0.35);
    outline-offset: 2px;
  }

  .active {
    border-color: rgba(9, 105, 218, 0.24);
    background: #eef6ff;
    color: var(--color-accent);
  }

  button span {
    display: block;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  @media (max-width: 720px) {
    .sidebar {
      width: 100%;
      min-width: 0;
      border-right: 0;
      border-bottom: 1px solid var(--color-border);
    }

    .brand {
      min-height: 56px;
      height: auto;
      padding: 10px 12px;
    }

    nav {
      grid-template-columns: repeat(3, minmax(0, 1fr));
      padding: 8px;
    }

    button {
      gap: 8px;
      min-height: 38px;
      padding: 0 8px;
    }
  }

  @media (max-width: 640px) {
    nav {
      grid-template-columns: repeat(2, minmax(0, 1fr));
    }

    button span {
      overflow: visible;
      text-overflow: clip;
      white-space: normal;
      overflow-wrap: anywhere;
      word-break: break-word;
      line-height: 1.2;
    }
  }
</style>
