import type {
  AiMaterialTrust,
  AiProviderBoundaryState,
  AiRiskLevel,
  AppError,
  CatalogItemType,
  HealthStatus,
  JobEventType,
  JobStatus,
  JobType,
  SideEffectClass,
  SourceConfigStatus,
  SourceKind,
  StageStatus,
  VersionStatus
} from '$lib/types/ipc';
import { formatMessage, t } from '$lib/i18n/i18n.svelte';
import type { MessageKey } from '$lib/i18n/messages';

type CatalogSortKey = 'relevance' | 'name' | 'source' | 'type' | 'updatedAt';
type FavoriteFilter = '' | 'favorited' | 'notFavorited';
type StatusFilter = 'all' | 'none';

const navigationLabelKeys: Record<string, MessageKey> = {
  dashboard: 'nav.dashboard',
  discover: 'nav.discover',
  favorites: 'nav.favorites',
  health: 'nav.health',
  'ai-explain': 'dashboard.aiExplanations',
  activity: 'nav.activity',
  settings: 'nav.settings'
};

const stageStatusLabelKeys: Record<StageStatus, MessageKey> = {
  ok: 'status.ok',
  unknown: 'status.unknown',
  manualOnly: 'status.manualOnly',
  unsupported: 'status.unsupported'
};

const sourceKindLabelKeys: Record<SourceKind, MessageKey> = {
  officialRegistry: 'sourceKind.officialRegistry',
  gitHubRepository: 'sourceKind.gitHubRepository',
  localSkillDirectory: 'sourceKind.localSkillDirectory',
  customJsonCatalog: 'sourceKind.customJsonCatalog',
  openSkillsCatalog: 'sourceKind.openSkillsCatalog'
};

const sourceConfigStatusLabelKeys: Record<SourceConfigStatus, MessageKey> = {
  configured: 'sourceConfig.configured',
  missing: 'sourceConfig.missing',
  corrupt: 'sourceConfig.corrupt'
};

const catalogItemTypeLabelKeys: Record<CatalogItemType, MessageKey> = {
  mcpServer: 'catalog.mcpServer',
  agentSkill: 'catalog.agentSkill'
};

const catalogSortLabelKeys: Record<CatalogSortKey, MessageKey> = {
  relevance: 'sort.relevance',
  name: 'sort.name',
  source: 'sort.source',
  type: 'sort.type',
  updatedAt: 'sort.updatedAt'
};

const favoriteFilterLabelKeys: Record<FavoriteFilter, MessageKey> = {
  '': 'filters.allFavorites',
  favorited: 'filters.favorited',
  notFavorited: 'filters.notFavorited'
};

const healthStatusLabelKeys: Record<HealthStatus | StatusFilter, MessageKey> = {
  all: 'filters.allStatuses',
  none: 'status.notChecked',
  ok: 'status.ok',
  broken: 'status.broken',
  authRequired: 'status.authRequired',
  unknown: 'status.unknown'
};

const versionStatusLabelKeys: Record<VersionStatus | StatusFilter, MessageKey> = {
  all: 'filters.allStatuses',
  none: 'status.notChecked',
  current: 'status.current',
  outdated: 'status.outdated',
  unknown: 'status.unknown'
};

const jobStatusLabelKeys: Record<JobStatus, MessageKey> = {
  running: 'job.running',
  succeeded: 'job.succeeded',
  failed: 'job.failed',
  partial: 'job.partial',
  cancelled: 'job.cancelled'
};

const jobTypeLabelKeys: Record<JobType, MessageKey> = {
  healthCheck: 'job.healthCheck',
  versionCheck: 'job.versionCheck',
  aiExplain: 'dashboard.aiExplanations'
};

const jobEventTypeLabelKeys: Record<JobEventType, MessageKey> = {
  started: 'job.eventStarted',
  progress: 'job.eventProgress',
  itemStarted: 'job.eventItemStarted',
  itemFinished: 'job.eventItemFinished',
  warning: 'job.eventWarning',
  error: 'job.error',
  cancelled: 'job.eventCancelled',
  finished: 'job.eventFinished'
};

const aiRiskLevelLabelKeys: Record<AiRiskLevel, MessageKey> = {
  low: 'ai.risk.low',
  medium: 'ai.risk.medium',
  high: 'ai.risk.high',
  unknown: 'ai.risk.unknown'
};

const aiProviderBoundaryLabelKeys: Record<AiProviderBoundaryState, MessageKey> = {
  disabled: 'ai.boundary.disabled',
  missingSecret: 'ai.boundary.missingSecret',
  materialOnly: 'ai.boundary.materialOnly'
};

const aiMaterialTrustLabelKeys: Record<AiMaterialTrust, MessageKey> = {
  backendVerified: 'ai.trust.backendVerified',
  cachedMetadata: 'ai.trust.cachedMetadata',
  localResult: 'ai.trust.localResult'
};

const sideEffectLabelKeys: Record<SideEffectClass | 'none', MessageKey> = {
  readOnlyMock: 'sideEffect.readOnlyMock',
  readOnly: 'sideEffect.readOnly',
  localWrite: 'sideEffect.localWrite',
  network: 'sideEffect.network',
  externalProcess: 'sideEffect.externalProcess',
  none: 'sideEffect.none'
};

const errorMessageKeys: Record<string, MessageKey> = {
  ACTIVITY_COMMAND_FAILED: 'errors.activityCommandFailed',
  CATALOG_COMMAND_FAILED: 'errors.catalogCommandFailed',
  COMMAND_FAILED: 'errors.dashboardCommandFailed',
  DASHBOARD_COMMAND_FAILED: 'errors.dashboardCommandFailed',
  FAVORITES_COMMAND_FAILED: 'errors.favoritesCommandFailed',
  JOB_COMMAND_FAILED: 'errors.jobCommandFailed',
  SETTINGS_COMMAND_FAILED: 'errors.settingsCommandFailed',
  SOURCES_COMMAND_FAILED: 'errors.sourcesCommandFailed'
};

const errorMessageValueKeys: Record<string, MessageKey> = {
  'AI explain is disabled; safe material preview remains available.': 'errors.aiExplainDisabled',
  'AI provider key is missing; configure a provider key before allowing provider calls.':
    'errors.aiProviderKeyMissing',
  'Browser preview jobs finish immediately and cannot be cancelled.':
    'errors.browserPreviewJobsCannotCancel',
  'Catalog item was not found.': 'errors.catalogItemNotFound',
  'Favorites import payload is not valid JSON.': 'errors.favoritesImportInvalidJson',
  'Favorites import payload uses an unsupported schema.': 'errors.favoritesImportUnsupportedSchema',
  'History limit is invalid.': 'errors.historyLimitInvalid',
  'Job was not found.': 'errors.jobNotFound',
  'Network is disabled; provider calls require network to be enabled.': 'errors.networkDisabled',
  'Source sync requires the Tauri backend in this stage slice.': 'errors.sourceSyncNeedsBackend'
};

const errorRemediationKeys: Record<string, MessageKey> = {
  'Enable AI explain in Settings to save a local explanation.': 'errors.enableAiExplain',
  'Enable Network in Settings before allowing provider calls.': 'errors.enableNetwork',
  'Retry after the app finishes starting.': 'errors.retryAfterStartup',
  'Retry from the dashboard toolbar after the app finishes starting.': 'errors.retryDashboard',
  'Save an AI provider key source in Settings.': 'errors.saveProviderKey'
};

const navigationMessageKeys: Record<string, MessageKey> = {
  dashboard: 'dashboard.navMessage.dashboard',
  discover: 'dashboard.navMessage.discover',
  favorites: 'dashboard.navMessage.favorites',
  health: 'dashboard.navMessage.health',
  'ai-explain': 'dashboard.navMessage.aiExplain',
  activity: 'dashboard.navMessage.activity',
  settings: 'dashboard.navMessage.settings'
};

const unavailableLabelKeys: Record<string, MessageKey> = {
  'ai-explain-provider': 'dashboard.unavailable.aiProviderCalls',
  health: 'dashboard.unavailable.healthChecks',
  version: 'dashboard.unavailable.versionChecks'
};

const unavailableMessageKeys: Record<string, MessageKey> = {
  'ai-explain-provider': 'dashboard.unavailable.aiProviderCallsMessage',
  health: 'dashboard.unavailable.healthChecksMessage',
  version: 'dashboard.unavailable.versionChecksMessage'
};

const activityMessageKeys: Record<string, MessageKey> = {
  'AI explain job finished.': 'job.activityAiExplainFinished',
  'AI explain job started.': 'job.activityAiExplainStarted',
  'AI provider response mapped into a structured explanation; raw payload was not saved.':
    'job.aiProviderMapped',
  'Building fake-provider explanation from redacted material.': 'job.buildingFakeProvider',
  'Building provider-free explanation from redacted material.': 'job.buildingProviderFree',
  'Cached metadata is present; no external execution was performed.':
    'job.activityCachedMetadataPresent',
  'Catalog item was not found.': 'job.activityCatalogItemNotFound',
  'Calling configured AI provider with redacted material.': 'job.callingAiProvider',
  'Fake provider response mapped into a structured explanation; no external request was sent.':
    'job.fakeProviderMapped',
  'Favorites imported from JSON payload.': 'job.favoritesImported',
  'Generated structured local explanation; no provider call was made.': 'job.generatedLocalExplanation',
  'Health check job finished.': 'job.activityHealthFinished',
  'Health check job started.': 'job.activityHealthStarted',
  'No local health result is available for this item yet.': 'job.activityNoHealthResult',
  'No local version result is available for this item yet.': 'job.activityNoVersionResult',
  'Sample catalog items seeded.': 'job.sampleCatalogSeeded',
  'Version check job finished.': 'job.activityVersionFinished',
  'Version check job started.': 'job.activityVersionStarted',
  'Checking cached health metadata.': 'job.checkingHealthMetadata',
  'Checking cached version metadata.': 'job.checkingVersionMetadata',
  'Source sync completed from local custom JSON.': 'sources.syncCompletedCustomJson',
  'Source sync completed from local metadata.': 'sources.syncCompletedLocalMetadata'
};

const aiMaterialTitleKeys: Record<string, MessageKey> = {
  'Cached Metadata': 'ai.material.cachedMetadata',
  'Catalog Item': 'ai.material.catalogItem',
  'Latest Health Result': 'ai.material.latestHealthResult',
  'Latest Version Result': 'ai.material.latestVersionResult'
};

const aiMaterialFactKeys: Record<string, MessageKey> = {
  Capability: 'ai.fact.capability',
  Checked: 'ai.fact.checked',
  Installed: 'ai.fact.installed',
  Latest: 'ai.fact.latest',
  Message: 'ai.fact.message',
  Name: 'ai.fact.name',
  Source: 'ai.fact.source',
  Status: 'ai.fact.status',
  Summary: 'ai.fact.summary',
  Type: 'ai.fact.type'
};

const aiRiskCategoryKeys: Record<string, MessageKey> = {
  executionBoundary: 'ai.category.executionBoundary',
  health: 'ai.category.health',
  metadata: 'ai.category.metadata',
  promptBoundary: 'ai.category.promptBoundary',
  redaction: 'ai.category.redaction',
  version: 'ai.category.version'
};

const aiMaterialRoleKeys: Record<string, MessageKey> = {
  dataOnlyNeverInstruction: 'ai.materialRole.dataOnlyNeverInstruction'
};

const aiRedactionPolicyKeys: Record<string, MessageKey> = {
  metadataOnlyBoundedRedacted: 'ai.redactionPolicy.metadataOnlyBoundedRedacted'
};

const storageMessageKeys: Record<string, MessageKey> = {
  'Browser preview settings updated locally.': 'storage.settingsUpdated',
  'Browser preview uses an in-memory settings fallback.': 'storage.browserPreviewFallback',
  'Local storage is initialized.': 'storage.initialized'
};

const aiProviderMessageKeys: Record<string, MessageKey> = {
  'AI explain is enabled, but browser preview has no provider key reference.':
    'ai.provider.missingReference',
  'AI explain is enabled, but no provider key reference is configured.':
    'ai.provider.missingReference',
  'AI explain provider is disabled; local material preview remains read-only.': 'ai.provider.disabled',
  'Provider credentials are configured; browser preview provider calls use a local fake adapter.':
    'ai.provider.configuredFake',
  'Provider credentials are configured; provider calls require an explicit allowProviderCall gate.':
    'ai.provider.configuredExplicit'
};

const aiRiskMessageKeys: Record<string, MessageKey> = {
  'A scripts directory was reported by cached metadata; execution remains disabled.':
    'ai.message.scriptsDirectory',
  'Instruction-like text was detected in untrusted metadata and kept out of the system instruction.':
    'ai.message.instructionLikeText',
  'Sensitive-looking metadata was redacted before AI material assembly.':
    'ai.message.sensitiveRedacted'
};

export function navigationLabel(id: string, fallback: string): string {
  const key = navigationLabelKeys[id];
  return key ? t(key) : fallback;
}

export function navigationMessageLabel(id: string, fallback: string): string {
  const key = navigationMessageKeys[id];
  return key ? t(key) : fallback;
}

export function stageStatusLabel(status: StageStatus): string {
  return t(stageStatusLabelKeys[status]);
}

export function sourceKindLabel(kind: SourceKind): string {
  return t(sourceKindLabelKeys[kind]);
}

export function sourceConfigStatusLabel(status: SourceConfigStatus): string {
  return t(sourceConfigStatusLabelKeys[status]);
}

export function catalogItemTypeLabel(itemType: '' | CatalogItemType): string {
  return itemType === '' ? t('catalog.allTypes') : t(catalogItemTypeLabelKeys[itemType]);
}

export function catalogSortLabel(sortKey: CatalogSortKey): string {
  return t(catalogSortLabelKeys[sortKey]);
}

export function favoriteFilterLabel(filter: FavoriteFilter): string {
  return t(favoriteFilterLabelKeys[filter]);
}

export function healthStatusLabel(status: HealthStatus | StatusFilter): string {
  return t(healthStatusLabelKeys[status]);
}

export function versionStatusLabel(status: VersionStatus | StatusFilter): string {
  return t(versionStatusLabelKeys[status]);
}

export function jobStatusLabel(status: JobStatus): string {
  return t(jobStatusLabelKeys[status]);
}

export function jobTypeLabel(jobType: JobType): string {
  return t(jobTypeLabelKeys[jobType]);
}

export function jobEventTypeLabel(eventType: string): string {
  const key = jobEventTypeLabelKeys[eventType as JobEventType];
  return key ? t(key) : eventType;
}

export function riskLevelLabel(level: AiRiskLevel): string {
  return t(aiRiskLevelLabelKeys[level]);
}

export function providerBoundaryStateLabel(state: AiProviderBoundaryState | 'unknown'): string {
  return state === 'unknown' ? t('status.unknown') : t(aiProviderBoundaryLabelKeys[state]);
}

export function materialTrustLabel(trust: AiMaterialTrust): string {
  return t(aiMaterialTrustLabelKeys[trust]);
}

export function materialSectionTitleLabel(title: string): string {
  const key = aiMaterialTitleKeys[title];
  return key ? t(key) : title;
}

export function materialFactLabel(label: string): string {
  const key = aiMaterialFactKeys[label];
  return key ? t(key) : label;
}

export function riskCategoryLabel(category: string): string {
  const key = aiRiskCategoryKeys[category];
  return key ? t(key) : category;
}

export function materialRoleLabel(role: string): string {
  const key = aiMaterialRoleKeys[role];
  return key ? t(key) : role;
}

export function redactionPolicyLabel(policy: string): string {
  const key = aiRedactionPolicyKeys[policy];
  return key ? t(key) : policy;
}

export function sideEffectLabel(sideEffect: SideEffectClass | 'none'): string {
  return t(sideEffectLabelKeys[sideEffect]);
}

export function appErrorMessage(error: AppError | undefined): string {
  if (!error) {
    return '';
  }

  const messageKey = errorMessageValueKeys[error.message];
  if (messageKey) {
    return t(messageKey);
  }

  const key = errorMessageKeys[error.code];
  return key ? t(key) : error.message;
}

export function appErrorRemediation(error: AppError | undefined): string | undefined {
  if (!error?.remediation) {
    return undefined;
  }

  const key = errorRemediationKeys[error.remediation];
  return key ? t(key) : error.remediation;
}

export function dashboardUnavailableLabel(id: string, fallback: string): string {
  const key = unavailableLabelKeys[id];
  return key ? t(key) : fallback;
}

export function dashboardUnavailableMessage(id: string, fallback: string): string {
  const key = unavailableMessageKeys[id];
  return key ? t(key) : fallback;
}

export function activityMessageLabel(message: string): string {
  const key = activityMessageKeys[message];
  if (key) {
    return t(key);
  }

  const scheduledBatch = message.match(
    /^Scheduled batch (\d+)\/(\d+) with (\d+) item\(s\); max concurrency (\d+)\.$/
  );
  if (scheduledBatch) {
    return formatMessage('job.scheduledBatch', {
      batch: scheduledBatch[1],
      total: scheduledBatch[2],
      items: scheduledBatch[3],
      concurrency: scheduledBatch[4]
    });
  }

  const healthStatus = message.match(/^Health status: (ok|broken|authRequired|unknown)$/);
  if (healthStatus) {
    return formatMessage('job.healthStatus', {
      status: healthStatusLabel(healthStatus[1] as HealthStatus)
    });
  }

  const versionStatus = message.match(/^Version status: (current|outdated|unknown)$/);
  if (versionStatus) {
    return formatMessage('job.versionStatus', {
      status: versionStatusLabel(versionStatus[1] as VersionStatus)
    });
  }

  const aiExplanationSaved = message.match(/^AI explanation saved with (low|medium|high|unknown) risk\.$/);
  if (aiExplanationSaved) {
    return formatMessage('job.aiExplanationSaved', {
      risk: riskLevelLabel(aiExplanationSaved[1] as AiRiskLevel)
    });
  }

  const favoriteSaved = message.match(/^Favorite saved: (.+)$/);
  if (favoriteSaved) {
    return formatMessage('job.favoriteSaved', { name: favoriteSaved[1] });
  }

  const favoriteRemoved = message.match(/^Favorite removed: (.+)$/);
  if (favoriteRemoved) {
    return formatMessage('job.favoriteRemoved', { name: favoriteRemoved[1] });
  }

  const aiRiskKey = aiRiskMessageKeys[message];
  if (aiRiskKey) {
    return t(aiRiskKey);
  }

  const metadataBounded = message.match(/^(.+) has bounded cached metadata and local result context\.$/);
  if (metadataBounded) {
    return formatMessage('ai.message.metadataBounded', { name: metadataBounded[1] });
  }

  return message;
}

export function storageMessageLabel(message: string): string {
  const key = storageMessageKeys[message];
  return key ? t(key) : message;
}

export function aiProviderMessageLabel(message: string): string {
  const key = aiProviderMessageKeys[message];
  return key ? t(key) : message;
}
