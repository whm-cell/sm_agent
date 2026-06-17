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

export type DashboardAiExplanationSummary = {
  total: number;
  low: number;
  medium: number;
  high: number;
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
  aiExplanations: DashboardAiExplanationSummary;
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

export type AppLocale = 'zh-CN' | 'en-US';

export type StorageHealth = 'ok' | 'failClosed';

export type SecretStatus = {
  aiProviderKeyConfigured: boolean;
  githubTokenConfigured: boolean;
  mcpAuthTokenConfigured: boolean;
};

export type AppSettings = {
  locale: AppLocale;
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
  locale?: AppLocale;
  networkEnabled?: boolean;
  manualSyncOnly?: boolean;
  aiExplainEnabled?: boolean;
  cacheTtlMinutes?: number;
  safeOutputPolicy?: SafeOutputPolicy;
};

export type ProviderKind = 'openAiCompatible';

export type AiProviderProfile = {
  id: string;
  vendor: string;
  kind: ProviderKind;
  baseUrl: string;
  chatCompletionsUrl: string;
  model: string;
  apiKeyEnv: string;
  supportsStreaming: boolean;
  externalNetwork: boolean;
};

export type AiProviderKeySourceKind = 'env' | 'file' | 'missing';

export type AiProviderKeyStatus = {
  configured: boolean;
  source: AiProviderKeySourceKind;
  sourceToken: string;
  envVar: string;
  localFileName: string;
};

export type AiProviderStatusState = {
  requirementIds: string[];
  workstreamIds: string[];
  profiles: AiProviderProfile[];
  defaultProfileId: string;
  activeProfile: AiProviderProfile;
  key: AiProviderKeyStatus;
  message: string;
};

export type AiProviderKeySetRequest = {
  profileId: string;
  apiKey: string;
};

export type AiProviderKeyUnsetRequest = {
  profileId: string;
};

export type SourceKind =
  | 'officialRegistry'
  | 'gitHubRepository'
  | 'localSkillDirectory'
  | 'customJsonCatalog'
  | 'openSkillsCatalog';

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

export type CatalogSearchRank = {
  score: number;
  matchedFields: string[];
  rankReason: string;
};

export type CatalogItemRecord = {
  id: string;
  sourceId: string;
  sourceLabel: string;
  name: string;
  itemType: CatalogItemType;
  summary: string;
  metadata: CatalogMetadataSummary;
  searchRank?: CatalogSearchRank;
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

export type AiExplainMaterialRequest = {
  itemId: string;
};

export type AiExplainRequest = {
  itemId: string;
  allowProviderCall?: boolean;
};

export type AiExplanationGetRequest = {
  itemId: string;
};

export type AiProviderBoundaryState = 'disabled' | 'missingSecret' | 'materialOnly';

export type AiProviderBoundary = {
  state: AiProviderBoundaryState;
  aiExplainEnabled: boolean;
  aiProviderKeyConfigured: boolean;
  message: string;
};

export type AiMaterialTrust = 'backendVerified' | 'cachedMetadata' | 'localResult';

export type AiMaterialFact = {
  label: string;
  value: string;
};

export type AiMaterialSection = {
  id: string;
  title: string;
  source: string;
  trust: AiMaterialTrust;
  untrusted: boolean;
  facts: AiMaterialFact[];
};

export type AiRiskLevel = 'low' | 'medium' | 'high' | 'unknown';

export type AiRiskHint = {
  level: AiRiskLevel;
  category: string;
  message: string;
};

export type AiPromptBoundary = {
  systemInstruction: string;
  untrustedMaterialRole: string;
  rules: string[];
};

export type AiRedactionReport = {
  policy: string;
  secretLikeValuesRedacted: boolean;
  localPathsRedacted: boolean;
  instructionLikeTextDetected: boolean;
  maxSectionItems: number;
  maxValueChars: number;
};

export type AiExplainMaterialState = {
  requirementIds: string[];
  workstreamIds: string[];
  item: CatalogItemRecord;
  provider: AiProviderBoundary;
  promptBoundary: AiPromptBoundary;
  material: AiMaterialSection[];
  riskHints: AiRiskHint[];
  redaction: AiRedactionReport;
};

export type AiExplanationReport = {
  overview: string;
  fitSummary: string;
  safetySummary: string;
  operationsSummary: string;
  recommendedNextSteps: string[];
};

export type AiExplanationRecord = {
  id: string;
  itemId: string;
  providerRef: string;
  summary: string;
  riskLevel: AiRiskLevel;
  report: AiExplanationReport;
  riskHints: AiRiskHint[];
  createdAt: string;
  updatedAt: string;
};

export type AiExplainRunState = {
  requirementIds: string[];
  workstreamIds: string[];
  material: AiExplainMaterialState;
  explanation: AiExplanationRecord;
  job: JobRecord;
  events: JobEventRecord[];
};

export type AiExplanationState = {
  requirementIds: string[];
  workstreamIds: string[];
  item: CatalogItemRecord;
  explanation: AiExplanationRecord | null;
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

export type JobType = 'healthCheck' | 'versionCheck' | 'aiExplain';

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
