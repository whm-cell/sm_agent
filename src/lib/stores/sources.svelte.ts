import {
  hasTauriIpc,
  aiExplain,
  aiExplanationGet,
  aiExplainMaterial,
  catalogGet,
  catalogSearch,
  sourcesCreate,
  sourcesDelete,
  sourcesList,
  sourcesSeedDefaults,
  sourcesSync,
  sourcesUpdate
} from '$lib/api/commands';
import { loadActivity } from '$lib/stores/activity.svelte';
import { favoriteForItem } from '$lib/stores/favorites.svelte';
import type {
  AppError,
  AiExplanationState,
  AiExplainRunState,
  AiExplainMaterialState,
  CatalogGetState,
  CatalogItemRecord,
  CatalogItemType,
  CatalogSearchRequest,
  CatalogState,
  SideEffectClass,
  SourceCreateRequest,
  SourceKind,
  SourceRecord,
  SourceSyncState,
  SourcesState
} from '$lib/types/ipc';

type SourceEditDraft = {
  label: string;
  enabled: boolean;
  networkAllowed: boolean;
};

type SourceCreateDraft = SourceCreateRequest;

type CatalogSearchDraft = {
  query: string;
  itemType: '' | CatalogItemType;
  sourceId: string;
  sourceKind: '' | SourceKind;
  favoriteFilter: '' | 'favorited' | 'notFavorited';
  metadataKey: string;
  sortBy: CatalogSortKey;
};

export type CatalogSortKey = 'relevance' | 'name' | 'source' | 'type' | 'updatedAt';

const CATALOG_SEARCH_LIMIT = 250;

type SourcesStoreState = {
  state?: SourcesState;
  catalog?: CatalogState;
  detail?: CatalogGetState;
  aiMaterial?: AiExplainMaterialState;
  aiExplanation?: AiExplanationState;
  aiExplainRun?: AiExplainRunState;
  aiExplainSideEffect?: SideEffectClass;
  syncState?: SourceSyncState;
  edits: Record<string, SourceEditDraft>;
  createDraft: SourceCreateDraft;
  searchDraft: CatalogSearchDraft;
  loading: boolean;
  searching: boolean;
  detailLoading: boolean;
  aiMaterialLoading: boolean;
  aiExplainLoading: boolean;
  saving: boolean;
  syncingSourceId?: string;
  error?: AppError;
  source: 'tauri' | 'browserPreview';
};

export const sourcesStore = $state<SourcesStoreState>({
  edits: {},
  createDraft: defaultCreateDraft(),
  searchDraft: defaultSearchDraft(),
  loading: false,
  searching: false,
  detailLoading: false,
  aiMaterialLoading: false,
  aiExplainLoading: false,
  saving: false,
  source: 'browserPreview'
});

export async function loadSources(): Promise<void> {
  sourcesStore.loading = true;
  sourcesStore.error = undefined;

  try {
    const response = await sourcesList();
    applyState(response.data, commandSource());
  } catch (error) {
    sourcesStore.error = normalizeAppError(error);
  } finally {
    sourcesStore.loading = false;
  }
}

export async function seedDefaultSources(): Promise<void> {
  sourcesStore.saving = true;
  sourcesStore.error = undefined;

  try {
    const response = await sourcesSeedDefaults();
    applyState(response.data, commandSource());
  } catch (error) {
    sourcesStore.error = normalizeAppError(error);
  } finally {
    sourcesStore.saving = false;
  }
}

type SourceSyncOptions = {
  forceRefresh?: boolean;
};

export async function syncSource(
  source: SourceRecord,
  options: SourceSyncOptions = {}
): Promise<void> {
  sourcesStore.syncingSourceId = source.id;
  sourcesStore.error = undefined;

  try {
    const response = await sourcesSync({
      sourceId: source.id,
      forceRefresh: options.forceRefresh
    });
    sourcesStore.syncState = response.data;
    sourcesStore.catalog = response.data.catalog;
    reconcileDetailWithCatalog();
    sourcesStore.source = commandSource();
    await loadActivity();
  } catch (error) {
    sourcesStore.error = normalizeAppError(error);
  } finally {
    sourcesStore.syncingSourceId = undefined;
  }
}

export async function searchCatalog(): Promise<void> {
  sourcesStore.searching = true;
  sourcesStore.error = undefined;

  try {
    const request: CatalogSearchRequest = {
      query: sourcesStore.searchDraft.query.trim() || undefined,
      itemType: sourcesStore.searchDraft.itemType || undefined,
      sourceId: sourcesStore.searchDraft.sourceId || undefined,
      limit: CATALOG_SEARCH_LIMIT
    };
    const response = await catalogSearch(request);
    sourcesStore.catalog = response.data;
    reconcileDetailWithCatalog();
    sourcesStore.source = commandSource();
  } catch (error) {
    sourcesStore.error = normalizeAppError(error);
  } finally {
    sourcesStore.searching = false;
  }
}

export async function loadCatalogDetail(itemId: string): Promise<void> {
  sourcesStore.detailLoading = true;
  sourcesStore.error = undefined;

  try {
    const response = await catalogGet({ itemId });
    const catalogItem = sourcesStore.catalog?.items.find((item) => item.id === response.data.item.id);
    sourcesStore.detail = response.data;
    if (catalogItem?.searchRank) {
      sourcesStore.detail = {
        ...response.data,
        item: {
          ...response.data.item,
          searchRank: catalogItem.searchRank
        }
      };
    }
    sourcesStore.aiMaterial = undefined;
    sourcesStore.aiExplanation = undefined;
    sourcesStore.aiExplainRun = undefined;
    sourcesStore.aiExplainSideEffect = undefined;
    sourcesStore.source = commandSource();
    await loadAiExplanation(itemId);
  } catch (error) {
    sourcesStore.error = normalizeAppError(error);
  } finally {
    sourcesStore.detailLoading = false;
  }
}

export async function loadAiExplainMaterial(itemId: string): Promise<void> {
  sourcesStore.aiMaterialLoading = true;
  sourcesStore.error = undefined;

  try {
    const response = await aiExplainMaterial({ itemId });
    sourcesStore.aiMaterial = response.data;
    sourcesStore.source = commandSource();
  } catch (error) {
    sourcesStore.error = normalizeAppError(error);
  } finally {
    sourcesStore.aiMaterialLoading = false;
  }
}

export async function loadAiExplanation(itemId: string): Promise<void> {
  try {
    const response = await aiExplanationGet({ itemId });
    sourcesStore.aiExplanation = response.data;
    sourcesStore.source = commandSource();
  } catch (error) {
    sourcesStore.error = normalizeAppError(error);
  }
}

export async function generateAiExplanation(
  itemId: string,
  options: { allowProviderCall?: boolean } = {}
): Promise<void> {
  sourcesStore.aiExplainLoading = true;
  sourcesStore.error = undefined;

  try {
    const response = await aiExplain({ itemId, allowProviderCall: options.allowProviderCall });
    sourcesStore.aiExplainRun = response.data;
    sourcesStore.aiExplainSideEffect = response.sideEffect;
    sourcesStore.aiMaterial = response.data.material;
    sourcesStore.aiExplanation = {
      requirementIds: response.data.requirementIds,
      workstreamIds: response.data.workstreamIds,
      item: response.data.material.item,
      explanation: response.data.explanation
    };
    sourcesStore.source = commandSource();
    await loadActivity();
  } catch (error) {
    sourcesStore.error = normalizeAppError(error);
  } finally {
    sourcesStore.aiExplainLoading = false;
  }
}

export function closeCatalogDetail(): void {
  sourcesStore.detail = undefined;
  sourcesStore.aiMaterial = undefined;
  sourcesStore.aiExplanation = undefined;
  sourcesStore.aiExplainRun = undefined;
  sourcesStore.aiExplainSideEffect = undefined;
}

export async function createSource(): Promise<void> {
  sourcesStore.saving = true;
  sourcesStore.error = undefined;

  try {
    const response = await sourcesCreate({
      ...sourcesStore.createDraft,
      label: sourcesStore.createDraft.label.trim(),
      location: sourcesStore.createDraft.location?.trim()
    });
    sourcesStore.createDraft = defaultCreateDraft();
    applyState(response.data, commandSource());
  } catch (error) {
    sourcesStore.error = normalizeAppError(error);
  } finally {
    sourcesStore.saving = false;
  }
}

export async function saveSource(source: SourceRecord): Promise<void> {
  const draft = sourcesStore.edits[source.id];
  if (!draft) {
    return;
  }

  sourcesStore.saving = true;
  sourcesStore.error = undefined;

  try {
    const response = await sourcesUpdate({
      id: source.id,
      label: draft.label.trim(),
      enabled: draft.enabled,
      networkAllowed: draft.networkAllowed
    });
    applyState(response.data, commandSource());
  } catch (error) {
    sourcesStore.error = normalizeAppError(error);
  } finally {
    sourcesStore.saving = false;
  }
}

export async function removeSource(source: SourceRecord): Promise<void> {
  sourcesStore.saving = true;
  sourcesStore.error = undefined;

  try {
    const response = await sourcesDelete({ id: source.id });
    applyState(response.data, commandSource());
  } catch (error) {
    sourcesStore.error = normalizeAppError(error);
  } finally {
    sourcesStore.saving = false;
  }
}

export function setSourceDraft(
  sourceId: string,
  patch: Partial<SourceEditDraft>
): void {
  const current = sourcesStore.edits[sourceId];
  if (!current) {
    return;
  }

  sourcesStore.edits[sourceId] = {
    ...current,
    ...patch
  };
}

export function updateCreateKind(kind: SourceKind): void {
  sourcesStore.createDraft.kind = kind;
  if (kind === 'localSkillDirectory') {
    sourcesStore.createDraft.networkAllowed = false;
  }
}

export function setSearchDraft(patch: Partial<CatalogSearchDraft>): void {
  sourcesStore.searchDraft = {
    ...sourcesStore.searchDraft,
    ...patch
  };
}

export function catalogViewItems(): CatalogItemRecord[] {
  const items = sourcesStore.catalog?.items ?? [];
  const sourceKindById = sourceKindIndex();
  const metadataKey = sourcesStore.searchDraft.metadataKey.trim().toLowerCase();

  return [...items]
    .filter((item) => {
      if (sourcesStore.searchDraft.sourceKind) {
        const sourceKind = sourceKindById.get(item.sourceId);
        if (sourceKind !== sourcesStore.searchDraft.sourceKind) {
          return false;
        }
      }

      if (sourcesStore.searchDraft.favoriteFilter === 'favorited' && !favoriteForItem(item.id)) {
        return false;
      }

      if (sourcesStore.searchDraft.favoriteFilter === 'notFavorited' && favoriteForItem(item.id)) {
        return false;
      }

      if (metadataKey.length > 0) {
        return item.metadata.keys.some((key) => key.toLowerCase().includes(metadataKey));
      }

      return true;
    })
    .sort(compareCatalogItems);
}

export function sourceAllowsNetwork(kind: SourceKind): boolean {
  return kind !== 'localSkillDirectory';
}

function reconcileDetailWithCatalog(): void {
  if (!sourcesStore.detail || !sourcesStore.catalog) {
    return;
  }

  if (!sourcesStore.catalog.items.some((item) => item.id === sourcesStore.detail?.item.id)) {
    sourcesStore.detail = undefined;
    sourcesStore.aiMaterial = undefined;
  } else {
    const current = sourcesStore.catalog.items.find((item) => item.id === sourcesStore.detail?.item.id);
    if (current) {
      sourcesStore.detail = {
        ...sourcesStore.detail,
        item: {
          ...sourcesStore.detail.item,
          searchRank: current.searchRank
        }
      };
    }
  }

  if (
    sourcesStore.aiMaterial &&
    sourcesStore.detail &&
    sourcesStore.aiMaterial.item.id !== sourcesStore.detail.item.id
  ) {
    sourcesStore.aiMaterial = undefined;
  }

  if (
    sourcesStore.aiExplanation &&
    sourcesStore.detail &&
    sourcesStore.aiExplanation.item.id !== sourcesStore.detail.item.id
  ) {
    sourcesStore.aiExplanation = undefined;
    sourcesStore.aiExplainRun = undefined;
  }
}

function applyState(state: SourcesState, source: 'tauri' | 'browserPreview'): void {
  sourcesStore.state = state;
  sourcesStore.source = source;
  sourcesStore.edits = Object.fromEntries(
    state.sources.map((sourceRecord) => [
      sourceRecord.id,
      {
        label: sourceRecord.label,
        enabled: sourceRecord.enabled,
        networkAllowed: sourceRecord.networkAllowed
      }
    ])
  );
}

function commandSource(): 'tauri' | 'browserPreview' {
  return hasTauriIpc() ? 'tauri' : 'browserPreview';
}

function defaultCreateDraft(): SourceCreateDraft {
  return {
    label: '',
    kind: 'customJsonCatalog',
    enabled: false,
    networkAllowed: false,
    location: 'https://'
  };
}

function defaultSearchDraft(): CatalogSearchDraft {
  return {
    query: '',
    itemType: '',
    sourceId: '',
    sourceKind: '',
    favoriteFilter: '',
    metadataKey: '',
    sortBy: 'relevance'
  };
}

function sourceKindIndex(): Map<string, SourceKind> {
  return new Map((sourcesStore.state?.sources ?? []).map((source) => [source.id, source.kind]));
}

function compareCatalogItems(left: CatalogItemRecord, right: CatalogItemRecord): number {
  const stableFallback = left.id.localeCompare(right.id);

  switch (sourcesStore.searchDraft.sortBy) {
    case 'relevance': {
      const leftScore = left.searchRank?.score ?? 0;
      const rightScore = right.searchRank?.score ?? 0;
      return (
        rightScore - leftScore ||
        left.name.localeCompare(right.name, undefined, { sensitivity: 'base' }) ||
        stableFallback
      );
    }
    case 'source':
      return (
        left.sourceLabel.localeCompare(right.sourceLabel, undefined, { sensitivity: 'base' }) ||
        left.name.localeCompare(right.name, undefined, { sensitivity: 'base' }) ||
        stableFallback
      );
    case 'type':
      return (
        left.itemType.localeCompare(right.itemType) ||
        left.name.localeCompare(right.name, undefined, { sensitivity: 'base' }) ||
        stableFallback
      );
    case 'updatedAt':
      return (
        right.updatedAt.localeCompare(left.updatedAt) ||
        left.name.localeCompare(right.name, undefined, { sensitivity: 'base' }) ||
        stableFallback
      );
    case 'name':
      return (
        left.name.localeCompare(right.name, undefined, { sensitivity: 'base' }) ||
        stableFallback
      );
  }
}

function normalizeAppError(error: unknown): AppError {
  if (typeof error === 'object' && error !== null && 'code' in error && 'message' in error) {
    return error as AppError;
  }

  return {
    code: 'SOURCES_COMMAND_FAILED',
    message: 'The sources command failed before returning a typed error.',
    retryable: true,
    remediation: 'Retry after the app finishes starting.'
  };
}
