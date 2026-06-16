import {
  catalogList,
  catalogSeedSamples,
  favoritesDelete,
  favoritesExportJson,
  favoritesImportJson,
  favoritesList,
  favoritesUpsert,
  hasTauriIpc
} from '$lib/api/commands';
import { loadActivity } from '$lib/stores/activity.svelte';
import type {
  AppError,
  CatalogState,
  FavoriteRecord,
  FavoritesImportSummary,
  FavoritesState
} from '$lib/types/ipc';

export type FavoriteDraft = {
  note: string;
  tagsText: string;
};

type FavoritesStoreState = {
  catalog?: CatalogState;
  favorites?: FavoritesState;
  drafts: Record<string, FavoriteDraft>;
  exportPayload: string;
  importPayload: string;
  importSummary?: FavoritesImportSummary;
  loading: boolean;
  saving: boolean;
  error?: AppError;
  source: 'tauri' | 'browserPreview';
};

export const favoritesStore = $state<FavoritesStoreState>({
  drafts: {},
  exportPayload: '',
  importPayload: '',
  loading: false,
  saving: false,
  source: 'browserPreview'
});

export async function loadFavoritesWorkspace(): Promise<void> {
  favoritesStore.loading = true;
  favoritesStore.error = undefined;

  try {
    const [catalogResponse, favoritesResponse] = await Promise.all([catalogList(), favoritesList()]);
    favoritesStore.catalog = catalogResponse.data;
    applyFavorites(favoritesResponse.data);
    favoritesStore.source = commandSource();
  } catch (error) {
    favoritesStore.error = normalizeAppError(error);
  } finally {
    favoritesStore.loading = false;
  }
}

export async function loadFavorites(): Promise<void> {
  favoritesStore.error = undefined;

  try {
    const response = await favoritesList();
    applyFavorites(response.data);
    favoritesStore.source = commandSource();
  } catch (error) {
    favoritesStore.error = normalizeAppError(error);
  }
}

export async function seedSampleCatalog(): Promise<void> {
  favoritesStore.saving = true;
  favoritesStore.error = undefined;

  try {
    const response = await catalogSeedSamples();
    favoritesStore.catalog = response.data;
    favoritesStore.source = commandSource();
    await loadActivity();
  } catch (error) {
    favoritesStore.error = normalizeAppError(error);
  } finally {
    favoritesStore.saving = false;
  }
}

export async function saveFavorite(itemId: string): Promise<void> {
  const draft = favoritesStore.drafts[itemId] ?? { note: '', tagsText: '' };
  favoritesStore.saving = true;
  favoritesStore.error = undefined;

  try {
    const response = await favoritesUpsert({
      itemId,
      note: draft.note,
      tags: parseTags(draft.tagsText)
    });
    applyFavorites(response.data);
    favoritesStore.source = commandSource();
    await loadActivity();
  } catch (error) {
    favoritesStore.error = normalizeAppError(error);
  } finally {
    favoritesStore.saving = false;
  }
}

export async function removeFavorite(favorite: FavoriteRecord): Promise<void> {
  favoritesStore.saving = true;
  favoritesStore.error = undefined;

  try {
    const response = await favoritesDelete({ itemId: favorite.item.id });
    applyFavorites(response.data);
    favoritesStore.source = commandSource();
    await loadActivity();
  } catch (error) {
    favoritesStore.error = normalizeAppError(error);
  } finally {
    favoritesStore.saving = false;
  }
}

export async function exportFavoritesJson(): Promise<void> {
  favoritesStore.saving = true;
  favoritesStore.error = undefined;

  try {
    const response = await favoritesExportJson();
    favoritesStore.exportPayload = response.data.payload;
    favoritesStore.source = commandSource();
  } catch (error) {
    favoritesStore.error = normalizeAppError(error);
  } finally {
    favoritesStore.saving = false;
  }
}

export async function importFavoritesJson(): Promise<void> {
  favoritesStore.saving = true;
  favoritesStore.error = undefined;
  favoritesStore.importSummary = undefined;

  try {
    const response = await favoritesImportJson({ payload: favoritesStore.importPayload });
    applyFavorites(response.data.favorites);
    favoritesStore.importSummary = response.data.summary;
    favoritesStore.source = commandSource();
    await loadActivity();
  } catch (error) {
    favoritesStore.error = normalizeAppError(error);
  } finally {
    favoritesStore.saving = false;
  }
}

export function setFavoritesImportPayload(payload: string): void {
  favoritesStore.importPayload = payload;
}

export function setFavoriteDraft(itemId: string, patch: Partial<FavoriteDraft>): void {
  const current = favoritesStore.drafts[itemId] ?? { note: '', tagsText: '' };
  favoritesStore.drafts[itemId] = {
    ...current,
    ...patch
  };
}

export function favoriteDraftForItem(itemId: string): FavoriteDraft {
  const favorite = favoriteForItem(itemId);
  return (
    favoritesStore.drafts[itemId] ?? {
      note: favorite?.note ?? '',
      tagsText: favorite?.tags.join(', ') ?? ''
    }
  );
}

export function favoriteForItem(itemId: string): FavoriteRecord | undefined {
  return favoritesStore.favorites?.favorites.find((favorite) => favorite.item.id === itemId);
}

function applyFavorites(state: FavoritesState): void {
  favoritesStore.favorites = state;
  favoritesStore.drafts = Object.fromEntries(
    state.favorites.map((favorite) => [
      favorite.item.id,
      {
        note: favorite.note,
        tagsText: favorite.tags.join(', ')
      }
    ])
  );
}

function parseTags(tagsText: string): string[] {
  return tagsText
    .split(',')
    .map((tag) => tag.trim())
    .filter(Boolean);
}

function commandSource(): 'tauri' | 'browserPreview' {
  return hasTauriIpc() ? 'tauri' : 'browserPreview';
}

function normalizeAppError(error: unknown): AppError {
  if (typeof error === 'object' && error !== null && 'code' in error && 'message' in error) {
    return error as AppError;
  }

  return {
    code: 'FAVORITES_COMMAND_FAILED',
    message: 'The favorites command failed before returning a typed error.',
    retryable: true,
    remediation: 'Retry after the app finishes starting.'
  };
}
