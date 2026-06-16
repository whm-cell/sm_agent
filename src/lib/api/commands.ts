import { invoke } from '@tauri-apps/api/core';
import type {
  CommandResponse,
  ActivitySummary,
  CatalogGetRequest,
  CatalogGetState,
  CatalogSearchRequest,
  CatalogState,
  DashboardSummary,
  FavoriteDeleteRequest,
  FavoritesExportState,
  FavoritesImportRequest,
  FavoritesImportState,
  FavoriteUpsertRequest,
  FavoritesState,
  SourceCreateRequest,
  SourceDeleteRequest,
  SourceSyncRequest,
  SourceSyncState,
  SourcesState,
  SourceUpdateRequest,
  SettingsState,
  SettingsUpdateRequest
} from '$lib/types/ipc';

const commandGroups = [
  'sources_*',
  'catalog_*',
  'favorites_*',
  'health_*',
  'version_*',
  'ai_*',
  'dashboard_*',
  'activity_*',
  'settings_*'
];

let browserPreviewSettings: SettingsState = defaultBrowserPreviewSettings();
let browserPreviewSources: SourcesState = defaultBrowserPreviewSources([]);
let browserPreviewCatalog: CatalogState = defaultBrowserPreviewCatalog([]);
let browserPreviewFavorites: FavoritesState = defaultBrowserPreviewFavorites([]);
let browserPreviewActivity: ActivitySummary[] = [];

export function hasTauriIpc(): boolean {
  return typeof window !== 'undefined' && window.__TAURI_INTERNALS__ !== undefined;
}

export async function dashboardSummary(): Promise<CommandResponse<DashboardSummary>> {
  if (hasTauriIpc()) {
    return invoke<CommandResponse<DashboardSummary>>('dashboard_summary');
  }

  return {
    ok: true,
    sideEffect: 'readOnlyMock',
    data: browserPreviewDashboardSummary()
  };
}

export async function settingsGet(): Promise<CommandResponse<SettingsState>> {
  if (hasTauriIpc()) {
    return invoke<CommandResponse<SettingsState>>('settings_get');
  }

  return {
    ok: true,
    sideEffect: 'readOnlyMock',
    data: browserPreviewSettings
  };
}

export async function settingsUpdate(
  request: SettingsUpdateRequest
): Promise<CommandResponse<SettingsState>> {
  if (hasTauriIpc()) {
    return invoke<CommandResponse<SettingsState>>('settings_update', { request });
  }

  browserPreviewSettings = {
    ...browserPreviewSettings,
    settings: {
      ...browserPreviewSettings.settings,
      ...request,
      updatedAt: new Date().toISOString()
    },
    storage: {
      ...browserPreviewSettings.storage,
      message: 'Browser preview settings updated locally.'
    }
  };

  return {
    ok: true,
    sideEffect: 'localWrite',
    data: browserPreviewSettings
  };
}

export async function settingsReset(): Promise<CommandResponse<SettingsState>> {
  if (hasTauriIpc()) {
    return invoke<CommandResponse<SettingsState>>('settings_reset');
  }

  browserPreviewSettings = defaultBrowserPreviewSettings();

  return {
    ok: true,
    sideEffect: 'localWrite',
    data: browserPreviewSettings
  };
}

export async function sourcesList(): Promise<CommandResponse<SourcesState>> {
  if (hasTauriIpc()) {
    return invoke<CommandResponse<SourcesState>>('sources_list');
  }

  return {
    ok: true,
    sideEffect: 'readOnlyMock',
    data: browserPreviewSources
  };
}

export async function sourcesSeedDefaults(): Promise<CommandResponse<SourcesState>> {
  if (hasTauriIpc()) {
    return invoke<CommandResponse<SourcesState>>('sources_seed_defaults');
  }

  seedBrowserPreviewDefaultSources();

  return {
    ok: true,
    sideEffect: 'localWrite',
    data: browserPreviewSources
  };
}

export async function sourcesCreate(
  request: SourceCreateRequest
): Promise<CommandResponse<SourcesState>> {
  if (hasTauriIpc()) {
    return invoke<CommandResponse<SourcesState>>('sources_create', { request });
  }

  const id = `custom-${request.label.toLowerCase().replace(/[^a-z0-9]+/g, '-')}-${Date.now()}`;
  browserPreviewSources = defaultBrowserPreviewSources([
    ...browserPreviewSources.sources,
    {
      id,
      label: request.label.trim(),
      kind: request.kind,
      enabled: request.enabled,
      networkAllowed: request.networkAllowed,
      configuration: {
        status: request.location ? 'configured' : 'missing',
        locationDisplay: request.location
      },
      createdAt: new Date().toISOString(),
      updatedAt: new Date().toISOString()
    }
  ]);

  return {
    ok: true,
    sideEffect: 'localWrite',
    data: browserPreviewSources
  };
}

export async function sourcesUpdate(
  request: SourceUpdateRequest
): Promise<CommandResponse<SourcesState>> {
  if (hasTauriIpc()) {
    return invoke<CommandResponse<SourcesState>>('sources_update', { request });
  }

  browserPreviewSources = defaultBrowserPreviewSources(
    browserPreviewSources.sources.map((source) =>
      source.id === request.id
        ? {
            ...source,
            label: request.label ?? source.label,
            enabled: request.enabled ?? source.enabled,
            networkAllowed: request.networkAllowed ?? source.networkAllowed,
            updatedAt: new Date().toISOString()
          }
        : source
    )
  );

  return {
    ok: true,
    sideEffect: 'localWrite',
    data: browserPreviewSources
  };
}

export async function sourcesDelete(
  request: SourceDeleteRequest
): Promise<CommandResponse<SourcesState>> {
  if (hasTauriIpc()) {
    return invoke<CommandResponse<SourcesState>>('sources_delete', { request });
  }

  browserPreviewSources = defaultBrowserPreviewSources(
    browserPreviewSources.sources.filter((source) => source.id !== request.id)
  );

  return {
    ok: true,
    sideEffect: 'localWrite',
    data: browserPreviewSources
  };
}

export async function sourcesSync(
  request: SourceSyncRequest
): Promise<CommandResponse<SourceSyncState>> {
  if (hasTauriIpc()) {
    return invoke<CommandResponse<SourceSyncState>>('sources_sync', { request });
  }

  throw {
    code: 'VALIDATION_ERROR',
    message: 'Source sync requires the Tauri backend in this stage slice.',
    retryable: true
  };
}

export async function activityList(): Promise<CommandResponse<ActivitySummary[]>> {
  if (hasTauriIpc()) {
    return invoke<CommandResponse<ActivitySummary[]>>('activity_list');
  }

  return {
    ok: true,
    sideEffect: 'readOnlyMock',
    data: browserPreviewActivity
  };
}

export async function catalogList(): Promise<CommandResponse<CatalogState>> {
  if (hasTauriIpc()) {
    return invoke<CommandResponse<CatalogState>>('catalog_list');
  }

  return {
    ok: true,
    sideEffect: 'readOnlyMock',
    data: browserPreviewCatalog
  };
}

export async function catalogSearch(
  request: CatalogSearchRequest
): Promise<CommandResponse<CatalogState>> {
  if (hasTauriIpc()) {
    return invoke<CommandResponse<CatalogState>>('catalog_search', { request });
  }

  const query = request.query?.trim().toLowerCase() ?? '';
  const items = browserPreviewCatalog.items.filter((item) => {
    if (request.itemType && item.itemType !== request.itemType) return false;
    if (request.sourceId && item.sourceId !== request.sourceId) return false;
    return (
      query.length === 0 ||
      `${item.name} ${item.summary} ${item.sourceLabel}`.toLowerCase().includes(query)
    );
  });

  return {
    ok: true,
    sideEffect: 'readOnlyMock',
    data: defaultBrowserPreviewCatalog(items.slice(0, request.limit ?? 50))
  };
}

export async function catalogGet(
  request: CatalogGetRequest
): Promise<CommandResponse<CatalogGetState>> {
  if (hasTauriIpc()) {
    return invoke<CommandResponse<CatalogGetState>>('catalog_get', { request });
  }

  const item = browserPreviewCatalog.items.find((entry) => entry.id === request.itemId);
  if (!item) {
    throw {
      code: 'VALIDATION_ERROR',
      message: 'Catalog item was not found.',
      retryable: true
    };
  }

  return {
    ok: true,
    sideEffect: 'readOnlyMock',
    data: {
      requirementIds: ['REQ-002', 'REQ-003'],
      workstreamIds: ['WS-02', 'WS-03'],
      item
    }
  };
}

export async function catalogSeedSamples(): Promise<CommandResponse<CatalogState>> {
  if (hasTauriIpc()) {
    return invoke<CommandResponse<CatalogState>>('catalog_seed_samples');
  }

  seedBrowserPreviewDefaultSources();
  browserPreviewCatalog = defaultBrowserPreviewCatalog(defaultBrowserCatalogItems());
  recordPreviewActivity('catalog_seeded', 'Sample catalog items seeded.');

  return {
    ok: true,
    sideEffect: 'localWrite',
    data: browserPreviewCatalog
  };
}

function seedBrowserPreviewDefaultSources(): void {
  const existingIds = new Set(browserPreviewSources.sources.map((source) => source.id));
  const defaults = defaultBrowserSources().filter((source) => !existingIds.has(source.id));
  if (defaults.length > 0) {
    browserPreviewSources = defaultBrowserPreviewSources([...browserPreviewSources.sources, ...defaults]);
  }
}

export async function favoritesList(): Promise<CommandResponse<FavoritesState>> {
  if (hasTauriIpc()) {
    return invoke<CommandResponse<FavoritesState>>('favorites_list');
  }

  return {
    ok: true,
    sideEffect: 'readOnlyMock',
    data: browserPreviewFavorites
  };
}

export async function favoritesUpsert(
  request: FavoriteUpsertRequest
): Promise<CommandResponse<FavoritesState>> {
  if (hasTauriIpc()) {
    return invoke<CommandResponse<FavoritesState>>('favorites_upsert', { request });
  }

  const item = browserPreviewCatalog.items.find((catalogItem) => catalogItem.id === request.itemId);
  if (!item) {
    throw {
      code: 'VALIDATION_ERROR',
      message: 'Catalog item was not found.',
      retryable: true
    };
  }

  const favorite = {
    item,
    note: request.note ?? '',
    tags: request.tags ?? [],
    createdAt: new Date().toISOString(),
    updatedAt: new Date().toISOString()
  };
  const existing = browserPreviewFavorites.favorites.filter(
    (entry) => entry.item.id !== request.itemId
  );
  browserPreviewFavorites = defaultBrowserPreviewFavorites([favorite, ...existing]);
  recordPreviewActivity('favorite_saved', `Favorite saved: ${item.name}`);

  return {
    ok: true,
    sideEffect: 'localWrite',
    data: browserPreviewFavorites
  };
}

export async function favoritesDelete(
  request: FavoriteDeleteRequest
): Promise<CommandResponse<FavoritesState>> {
  if (hasTauriIpc()) {
    return invoke<CommandResponse<FavoritesState>>('favorites_delete', { request });
  }

  const item = browserPreviewFavorites.favorites.find((entry) => entry.item.id === request.itemId);
  browserPreviewFavorites = defaultBrowserPreviewFavorites(
    browserPreviewFavorites.favorites.filter((entry) => entry.item.id !== request.itemId)
  );
  recordPreviewActivity('favorite_removed', `Favorite removed: ${item?.item.name ?? request.itemId}`);

  return {
    ok: true,
    sideEffect: 'localWrite',
    data: browserPreviewFavorites
  };
}

export async function favoritesExportJson(): Promise<CommandResponse<FavoritesExportState>> {
  if (hasTauriIpc()) {
    return invoke<CommandResponse<FavoritesExportState>>('favorites_export_json');
  }

  const payload = JSON.stringify(
    {
      schema: 'mcpSkillsBrowserFavorites',
      version: 1,
      exportedAt: new Date().toISOString(),
      favorites: browserPreviewFavorites.favorites.map((favorite) => ({
        itemId: favorite.item.id,
        note: favorite.note,
        tags: favorite.tags
      }))
    },
    null,
    2
  );

  return {
    ok: true,
    sideEffect: 'readOnlyMock',
    data: {
      requirementIds: ['REQ-004'],
      workstreamIds: ['WS-04'],
      payload,
      summary: {
        exported: browserPreviewFavorites.favorites.length
      }
    }
  };
}

export async function favoritesImportJson(
  request: FavoritesImportRequest
): Promise<CommandResponse<FavoritesImportState>> {
  if (hasTauriIpc()) {
    return invoke<CommandResponse<FavoritesImportState>>('favorites_import_json', { request });
  }

  type FavoritesPreviewImportDocument = {
    schema?: string;
    version?: number;
    favorites?: Array<{ itemId?: string; note?: string; tags?: string[] }>;
  };
  let document: FavoritesPreviewImportDocument;
  try {
    document = JSON.parse(request.payload) as FavoritesPreviewImportDocument;
  } catch {
    throw {
      code: 'VALIDATION_ERROR',
      message: 'Favorites import payload is not valid JSON.',
      retryable: true
    };
  }
  if (document.schema !== 'mcpSkillsBrowserFavorites' || document.version !== 1) {
    throw {
      code: 'VALIDATION_ERROR',
      message: 'Favorites import payload uses an unsupported schema.',
      retryable: true
    };
  }

  const seen = new Set<string>();
  let created = 0;
  let updated = 0;
  let skippedMissingCatalog = 0;
  let skippedDuplicate = 0;
  for (const entry of document.favorites ?? []) {
    const itemId = entry.itemId?.trim() ?? '';
    if (seen.has(itemId)) {
      skippedDuplicate += 1;
      continue;
    }
    seen.add(itemId);

    const item = browserPreviewCatalog.items.find((catalogItem) => catalogItem.id === itemId);
    if (!item) {
      skippedMissingCatalog += 1;
      continue;
    }

    const existed = browserPreviewFavorites.favorites.some((favorite) => favorite.item.id === itemId);
    const existing = browserPreviewFavorites.favorites.filter((favorite) => favorite.item.id !== itemId);
    browserPreviewFavorites = defaultBrowserPreviewFavorites([
      {
        item,
        note: entry.note ?? '',
        tags: entry.tags ?? [],
        createdAt: new Date().toISOString(),
        updatedAt: new Date().toISOString()
      },
      ...existing
    ]);

    if (existed) {
      updated += 1;
    } else {
      created += 1;
    }
  }
  recordPreviewActivity('favorites_imported', 'Favorites imported from JSON payload.');

  return {
    ok: true,
    sideEffect: 'localWrite',
    data: {
      requirementIds: ['REQ-004'],
      workstreamIds: ['WS-04'],
      summary: {
        created,
        updated,
        skippedMissingCatalog,
        skippedDuplicate
      },
      favorites: browserPreviewFavorites
    }
  };
}

function defaultBrowserPreviewSettings(): SettingsState {
  return {
    requirementIds: ['REQ-002'],
    workstreamIds: ['WS-02'],
    settings: {
      networkEnabled: false,
      manualSyncOnly: true,
      aiExplainEnabled: false,
      cacheTtlMinutes: 1440,
      safeOutputPolicy: 'bounded',
      secrets: {
        aiProviderKeyConfigured: false,
        githubTokenConfigured: false,
        mcpAuthTokenConfigured: false
      },
      updatedAt: new Date().toISOString()
    },
    storage: {
      health: 'ok',
      databaseFileName: 'mcp-skills-browser.sqlite3',
      schemaVersion: 1,
      settingsInitialized: true,
      message: 'Browser preview uses an in-memory settings fallback.'
    }
  };
}

function defaultBrowserPreviewSources(sources: SourcesState['sources']): SourcesState {
  return {
    requirementIds: ['REQ-002'],
    workstreamIds: ['WS-02'],
    sources,
    summary: {
      total: sources.length,
      enabled: sources.filter((source) => source.enabled).length,
      networkAllowed: sources.filter((source) => source.networkAllowed).length,
      localOnly: sources.filter((source) => source.kind === 'localSkillDirectory').length
    }
  };
}

function defaultBrowserSources(): SourcesState['sources'] {
  return [
    {
      id: 'official-mcp-registry',
      label: 'Official MCP Registry',
      kind: 'officialRegistry',
      enabled: false,
      networkAllowed: false,
      configuration: {
        status: 'configured',
        locationDisplay: 'https://registry.modelcontextprotocol.io'
      },
      createdAt: new Date().toISOString(),
      updatedAt: new Date().toISOString()
    },
    {
      id: 'local-agent-skills',
      label: 'Local Agent Skills',
      kind: 'localSkillDirectory',
      enabled: true,
      networkAllowed: false,
      configuration: {
        status: 'configured',
        locationDisplay: 'local skill roots'
      },
      createdAt: new Date().toISOString(),
      updatedAt: new Date().toISOString()
    }
  ];
}

function defaultBrowserPreviewCatalog(items: CatalogState['items']): CatalogState {
  return {
    requirementIds: ['REQ-002', 'REQ-003'],
    workstreamIds: ['WS-02', 'WS-03'],
    items,
    summary: {
      total: items.length,
      mcpServers: items.filter((item) => item.itemType === 'mcpServer').length,
      agentSkills: items.filter((item) => item.itemType === 'agentSkill').length
    }
  };
}

function defaultBrowserCatalogItems(): CatalogState['items'] {
  const now = new Date().toISOString();
  return [
    {
      id: 'sample-mcp-filesystem',
      sourceId: 'official-mcp-registry',
      sourceLabel: 'Official MCP Registry',
      name: 'Filesystem MCP Server',
      itemType: 'mcpServer',
      summary: 'Sample cached MCP server metadata for favorites and dashboard smoke.',
      metadata: {
        keys: ['capability', 'origin'],
        capabilities: ['filesystem'],
        provenance: [{ label: 'Adapter', value: 'sampleCatalog' }],
        safety: [
          'Rendered from cached metadata as plain text.',
          'No MCP tools or skill scripts are executed from this detail view.',
          'MCP initialize, health checks, and version checks remain disabled before STAGE-04.'
        ]
      },
      createdAt: now,
      updatedAt: now
    },
    {
      id: 'sample-agent-skill-browser',
      sourceId: 'local-agent-skills',
      sourceLabel: 'Local Agent Skills',
      name: 'Browser Control Skill',
      itemType: 'agentSkill',
      summary: 'Sample local Agent Skill metadata; does not execute any skill scripts.',
      metadata: {
        keys: ['capability', 'origin'],
        capabilities: ['browser'],
        provenance: [{ label: 'Adapter', value: 'sampleCatalog' }],
        safety: [
          'Rendered from cached metadata as plain text.',
          'No MCP tools or skill scripts are executed from this detail view.',
          'Skill scripts, references, and assets are not opened or executed.'
        ]
      },
      createdAt: now,
      updatedAt: now
    }
  ];
}

function defaultBrowserPreviewFavorites(favorites: FavoritesState['favorites']): FavoritesState {
  return {
    requirementIds: ['REQ-002'],
    workstreamIds: ['WS-02'],
    favorites,
    summary: {
      total: favorites.length,
      tagged: favorites.filter((favorite) => favorite.tags.length > 0).length
    }
  };
}

function browserPreviewDashboardSummary(): DashboardSummary {
  const latestActivity =
    browserPreviewActivity.length > 0
      ? browserPreviewActivity[browserPreviewActivity.length - 1]
      : undefined;
  const metadataKeys = new Set(
    browserPreviewCatalog.items.flatMap((item) => item.metadata.keys)
  ).size;
  const catalogTotal = browserPreviewCatalog.summary.total;

  return {
    productName: 'MCP Skills Browser',
    stage: 'STAGE-03',
    requirementIds: ['REQ-002', 'REQ-003', 'REQ-004'],
    workstreamIds: ['WS-02', 'WS-03', 'WS-04'],
    commandGroups,
    securityBoundaries: [
      'Dashboard reads local SQLite cache only',
      'No client config auto-write',
      'No default MCP tool or skill script execution',
      'Frontend has no external fetch',
      'Rust commands are typed and enumerated',
      'Health and version jobs stay unsupported before STAGE-04'
    ],
    navigation: [
      {
        id: 'dashboard',
        label: 'Dashboard',
        status: 'ok',
        message: 'Local cache summary is available from the read-only command boundary.'
      },
      {
        id: 'discover',
        label: 'Discover',
        status: 'ok',
        message: 'Cached source sync, catalog search, details, and favorites are available.'
      },
      {
        id: 'favorites',
        label: 'Favorites',
        status: 'ok',
        message: 'Favorites notes, tags, and JSON payload transfer are available locally.'
      },
      {
        id: 'health',
        label: 'Health & Versions',
        status: 'unsupported',
        message: 'Health and version jobs are not active before STAGE-04.'
      },
      {
        id: 'activity',
        label: 'Activity',
        status: 'manualOnly',
        message: 'Local activity events can be read; JobRunner streaming is still pending.'
      },
      {
        id: 'settings',
        label: 'Settings',
        status: 'ok',
        message: 'Local settings are available through the backend command boundary.'
      }
    ],
    cache: {
      sources: {
        ...browserPreviewSources.summary,
        configured: browserPreviewSources.sources.filter(
          (source) => source.configuration.status === 'configured'
        ).length,
        missing: browserPreviewSources.sources.filter(
          (source) => source.configuration.status === 'missing'
        ).length,
        corrupt: browserPreviewSources.sources.filter(
          (source) => source.configuration.status === 'corrupt'
        ).length
      },
      catalog: {
        total: browserPreviewCatalog.summary.total,
        mcpServers: browserPreviewCatalog.summary.mcpServers,
        agentSkills: browserPreviewCatalog.summary.agentSkills,
        metadataKeys
      },
      favorites: {
        total: browserPreviewFavorites.summary.total,
        tagged: browserPreviewFavorites.summary.tagged,
        coveragePercent:
          catalogTotal === 0
            ? 0
            : Math.min(Math.floor((browserPreviewFavorites.summary.total * 100) / catalogTotal), 100)
      },
      activity: {
        totalLoaded: browserPreviewActivity.length,
        latestEventType: latestActivity?.eventType,
        latestTimestamp: latestActivity?.timestamp
      },
      unavailable: [
        {
          id: 'health',
          label: 'Health checks',
          status: 'unsupported',
          message: 'Health checks are planned for STAGE-04 and do not run from Dashboard.'
        },
        {
          id: 'version',
          label: 'Version checks',
          status: 'unsupported',
          message: 'Version checks are planned for STAGE-04 and do not run from Dashboard.'
        }
      ]
    },
    activity: browserPreviewActivity,
    generatedAt: new Date().toISOString()
  };
}

function recordPreviewActivity(eventType: string, message: string): void {
  browserPreviewActivity = [
    ...browserPreviewActivity,
    {
      id: `browser-preview-${eventType}-${Date.now()}`,
      eventType,
      message,
      timestamp: new Date().toISOString()
    }
  ].slice(-50);
}
