export type SideEffectClass = 'readOnlyMock' | 'readOnly' | 'localWrite' | 'network' | 'externalProcess';

export type CommandResponse<T> = {
  ok: true;
  data: T;
  sideEffect: SideEffectClass;
};

export type AppError = {
  code: string;
  message: string;
  retryable: boolean;
  remediation?: string;
  jobId?: string;
  diagnosticId?: string;
};

export type StageStatus = 'ok' | 'unknown' | 'manualOnly' | 'unsupported';

export type NavigationSummary = {
  id: string;
  label: string;
  status: StageStatus;
  message: string;
};

export type ActivitySummary = {
  id: string;
  eventType: string;
  message: string;
  timestamp: string;
  jobId?: string;
};

export type DashboardSourcesCacheSummary = {
  total: number;
  enabled: number;
  networkAllowed: number;
  localOnly: number;
  configured: number;
  missing: number;
  corrupt: number;
};

export type DashboardCatalogCacheSummary = {
  total: number;
  mcpServers: number;
  agentSkills: number;
  metadataKeys: number;
};

export type DashboardFavoritesCacheSummary = {
  total: number;
  tagged: number;
  coveragePercent: number;
};

export type DashboardActivityCacheSummary = {
  totalLoaded: number;
  latestEventType?: string;
  latestTimestamp?: string;
};

export type DashboardHealthCacheSummary = {
  total: number;
  ok: number;
  broken: number;
  authRequired: number;
  unknown: number;
  latestTimestamp?: string;
};

export type DashboardVersionCacheSummary = {
  total: number;
  current: number;
  outdated: number;
  unknown: number;
  latestTimestamp?: string;
};

export type DashboardUnavailableSummary = {
  id: string;
  label: string;
  status: StageStatus;
  message: string;
};

export type DashboardCacheSummary = {
  sources: DashboardSourcesCacheSummary;
  catalog: DashboardCatalogCacheSummary;
  favorites: DashboardFavoritesCacheSummary;
  activity: DashboardActivityCacheSummary;
  health: DashboardHealthCacheSummary;
  versions: DashboardVersionCacheSummary;
  unavailable: DashboardUnavailableSummary[];
};

export type DashboardSummary = {
  productName: string;
  stage: string;
  requirementIds: string[];
  workstreamIds: string[];
  commandGroups: string[];
  securityBoundaries: string[];
  navigation: NavigationSummary[];
  cache: DashboardCacheSummary;
  activity: ActivitySummary[];
  generatedAt: string;
};

export type SafeOutputPolicy = 'bounded' | 'redactedOnly';

export type StorageHealth = 'ok' | 'failClosed';

export type SecretStatus = {
  aiProviderKeyConfigured: boolean;
  githubTokenConfigured: boolean;
  mcpAuthTokenConfigured: boolean;
};

export type AppSettings = {
  networkEnabled: boolean;
  manualSyncOnly: boolean;
  aiExplainEnabled: boolean;
  cacheTtlMinutes: number;
  safeOutputPolicy: SafeOutputPolicy;
  secrets: SecretStatus;
  updatedAt: string;
};

export type StorageSummary = {
  health: StorageHealth;
  databaseFileName: string;
  schemaVersion: number;
  settingsInitialized: boolean;
  message: string;
};

export type SettingsState = {
  requirementIds: string[];
  workstreamIds: string[];
  settings: AppSettings;
  storage: StorageSummary;
};

export type SettingsUpdateRequest = {
  networkEnabled?: boolean;
  manualSyncOnly?: boolean;
  aiExplainEnabled?: boolean;
  cacheTtlMinutes?: number;
  safeOutputPolicy?: SafeOutputPolicy;
};

export type SourceKind =
  | 'officialRegistry'
  | 'gitHubRepository'
  | 'localSkillDirectory'
  | 'customJsonCatalog';

export type SourceConfigStatus = 'configured' | 'missing' | 'corrupt';

export type SourceConfigSummary = {
  status: SourceConfigStatus;
  locationDisplay?: string;
};

export type SourceRecord = {
  id: string;
  label: string;
  kind: SourceKind;
  enabled: boolean;
  networkAllowed: boolean;
  configuration: SourceConfigSummary;
  createdAt: string;
  updatedAt: string;
};

export type SourceSummary = {
  total: number;
  enabled: number;
  networkAllowed: number;
  localOnly: number;
};

export type SourcesState = {
  requirementIds: string[];
  workstreamIds: string[];
  sources: SourceRecord[];
  summary: SourceSummary;
};

export type SourceCreateRequest = {
  label: string;
  kind: SourceKind;
  enabled: boolean;
  networkAllowed: boolean;
  location?: string;
};

export type SourceUpdateRequest = {
  id: string;
  label?: string;
  enabled?: boolean;
  networkAllowed?: boolean;
};

export type SourceDeleteRequest = {
  id: string;
};

export type CatalogItemType = 'mcpServer' | 'agentSkill';

export type CatalogMetadataFact = {
  label: string;
  value: string;
};

export type CatalogMetadataSummary = {
  keys: string[];
  capabilities: string[];
  provenance: CatalogMetadataFact[];
  safety: string[];
};

export type CatalogItemRecord = {
  id: string;
  sourceId: string;
  sourceLabel: string;
  name: string;
  itemType: CatalogItemType;
  summary: string;
  metadata: CatalogMetadataSummary;
  createdAt: string;
  updatedAt: string;
};

export type CatalogSummary = {
  total: number;
  mcpServers: number;
  agentSkills: number;
};

export type CatalogState = {
  requirementIds: string[];
  workstreamIds: string[];
  items: CatalogItemRecord[];
  summary: CatalogSummary;
};

export type CatalogGetRequest = {
  itemId: string;
};

export type CatalogGetState = {
  requirementIds: string[];
  workstreamIds: string[];
  item: CatalogItemRecord;
};

export type CatalogSearchRequest = {
  query?: string;
  itemType?: CatalogItemType;
  sourceId?: string;
  limit?: number;
};

export type SourceSyncRequest = {
  sourceId: string;
  forceRefresh?: boolean;
};

export type SourceSyncSummary = {
  itemsIndexed: number;
  stale: boolean;
  message: string;
};

export type SourceSyncState = {
  requirementIds: string[];
  workstreamIds: string[];
  sourceId: string;
  sourceKind: SourceKind;
  summary: SourceSyncSummary;
  catalog: CatalogState;
};

export type FavoriteHealthState = {
  status: HealthStatus;
  message: string;
  checkedAt: string;
};

export type FavoriteVersionState = {
  status: VersionStatus;
  installedVersion: string;
  latestVersion: string;
  checkedAt: string;
};

export type FavoriteRecord = {
  item: CatalogItemRecord;
  note: string;
  tags: string[];
  latestHealth?: FavoriteHealthState;
  latestVersion?: FavoriteVersionState;
  createdAt: string;
  updatedAt: string;
};

export type FavoritesSummary = {
  total: number;
  tagged: number;
};

export type FavoritesState = {
  requirementIds: string[];
  workstreamIds: string[];
  favorites: FavoriteRecord[];
  summary: FavoritesSummary;
};

export type FavoriteUpsertRequest = {
  itemId: string;
  note?: string;
  tags?: string[];
};

export type FavoriteDeleteRequest = {
  itemId: string;
};

export type FavoritesExportSummary = {
  exported: number;
};

export type FavoritesExportState = {
  requirementIds: string[];
  workstreamIds: string[];
  payload: string;
  summary: FavoritesExportSummary;
};

export type FavoritesImportRequest = {
  payload: string;
};

export type FavoritesImportSummary = {
  created: number;
  updated: number;
  skippedMissingCatalog: number;
  skippedDuplicate: number;
};

export type FavoritesImportState = {
  requirementIds: string[];
  workstreamIds: string[];
  summary: FavoritesImportSummary;
  favorites: FavoritesState;
};

export type JobType = 'healthCheck' | 'versionCheck';

export type JobStatus = 'running' | 'succeeded' | 'failed' | 'partial' | 'cancelled';

export type JobEventType =
  | 'started'
  | 'progress'
  | 'itemStarted'
  | 'itemFinished'
  | 'warning'
  | 'error'
  | 'cancelled'
  | 'finished';

export type HealthStatus = 'ok' | 'broken' | 'authRequired' | 'unknown';

export type VersionStatus = 'current' | 'outdated' | 'unknown';

export type JobItemRequest = {
  itemId: string;
};

export type JobItemsRequest = {
  itemIds: string[];
};

export type JobCancelRequest = {
  jobId: string;
};

export type JobHistoryRequest = {
  itemId: string;
  limit?: number;
};

export type ActivityGetRequest = {
  jobId: string;
};

export type JobRecord = {
  id: string;
  jobType: JobType;
  targetItemId?: string;
  status: JobStatus;
  message: string;
  startedAt: string;
  finishedAt?: string;
};

export type JobEventRecord = {
  jobId: string;
  eventType: JobEventType;
  itemId?: string;
  message: string;
  timestamp: string;
};

export type JobStreamEvent = {
  requirementIds: string[];
  workstreamIds: string[];
  event: JobEventRecord;
};

export type HealthCheckRecord = {
  id: string;
  itemId: string;
  status: HealthStatus;
  message: string;
  checkedAt: string;
};

export type VersionCheckRecord = {
  id: string;
  itemId: string;
  status: VersionStatus;
  installedVersion: string;
  latestVersion: string;
  checkedAt: string;
};

export type JobSchedulerSummary = {
  maxConcurrency: number;
  scheduledBatches: number;
  scheduledItems: number;
  parallelEvaluation: boolean;
};

export type JobRunSummary = {
  totalItems: number;
  succeeded: number;
  failed: number;
  unknown: number;
  partial: boolean;
  scheduler: JobSchedulerSummary;
};

export type JobRunState = {
  requirementIds: string[];
  workstreamIds: string[];
  job: JobRecord;
  events: JobEventRecord[];
  healthResults: HealthCheckRecord[];
  versionResults: VersionCheckRecord[];
  summary: JobRunSummary;
};

export type JobCancelState = {
  requirementIds: string[];
  workstreamIds: string[];
  job: JobRecord;
  event: JobEventRecord;
};

export type JobHistoryState = {
  requirementIds: string[];
  workstreamIds: string[];
  itemId: string;
  limit: number;
  healthResults: HealthCheckRecord[];
  versionResults: VersionCheckRecord[];
};

export type JobTranscriptSummary = {
  eventCount: number;
  persistedEventCount: number;
  streaming: string;
  externalExecution: boolean;
};

export type JobDetailState = {
  requirementIds: string[];
  workstreamIds: string[];
  job: JobRecord;
  events: JobEventRecord[];
  healthResults: HealthCheckRecord[];
  versionResults: VersionCheckRecord[];
  summary: JobRunSummary;
  transcript: JobTranscriptSummary;
};
