import {
  aiProviderKeySet,
  aiProviderKeyUnset,
  aiProviderStatus,
  hasTauriIpc,
  settingsGet,
  settingsReset,
  settingsUpdate
} from '$lib/api/commands';
import { setLocale } from '$lib/i18n/i18n.svelte';
import type {
  AiProviderStatusState,
  AppError,
  AppLocale,
  SafeOutputPolicy,
  SettingsState
} from '$lib/types/ipc';

type SettingsDraft = {
  locale: AppLocale;
  networkEnabled: boolean;
  manualSyncOnly: boolean;
  aiExplainEnabled: boolean;
  cacheTtlMinutes: number;
  safeOutputPolicy: SafeOutputPolicy;
};

type SettingsStoreState = {
  state?: SettingsState;
  providerStatus?: AiProviderStatusState;
  draft?: SettingsDraft;
  providerKeyDraft: string;
  loading: boolean;
  saving: boolean;
  error?: AppError;
  source: 'tauri' | 'browserPreview';
};

export const settingsStore = $state<SettingsStoreState>({
  providerKeyDraft: '',
  loading: false,
  saving: false,
  source: 'browserPreview'
});

export async function loadSettings(): Promise<void> {
  settingsStore.loading = true;
  settingsStore.error = undefined;

  try {
    const [settingsResponse, providerResponse] = await Promise.all([
      settingsGet(),
      aiProviderStatus()
    ]);
    applySettingsState(settingsResponse.data);
    settingsStore.providerStatus = providerResponse.data;
  } catch (error) {
    settingsStore.error = normalizeAppError(error);
  } finally {
    settingsStore.loading = false;
  }
}

export async function saveSettings(): Promise<void> {
  if (!settingsStore.draft) {
    return;
  }

  settingsStore.saving = true;
  settingsStore.error = undefined;

  try {
    const response = await settingsUpdate(settingsStore.draft);
    const providerResponse = await aiProviderStatus();
    applySettingsState(response.data);
    settingsStore.providerStatus = providerResponse.data;
  } catch (error) {
    settingsStore.error = normalizeAppError(error);
  } finally {
    settingsStore.saving = false;
  }
}

export async function resetSettings(): Promise<void> {
  settingsStore.saving = true;
  settingsStore.error = undefined;

  try {
    const response = await settingsReset();
    const providerResponse = await aiProviderStatus();
    applySettingsState(response.data);
    settingsStore.providerStatus = providerResponse.data;
  } catch (error) {
    settingsStore.error = normalizeAppError(error);
  } finally {
    settingsStore.saving = false;
  }
}

export function setProviderKeyDraft(value: string): void {
  settingsStore.providerKeyDraft = value;
}

export function setSettingsLocale(locale: AppLocale): void {
  if (!settingsStore.draft) {
    return;
  }

  settingsStore.draft.locale = locale;
  setLocale(locale);
}

export async function saveProviderKey(): Promise<void> {
  if (!settingsStore.providerStatus || settingsStore.providerKeyDraft.trim().length === 0) {
    return;
  }

  settingsStore.saving = true;
  settingsStore.error = undefined;

  try {
    const response = await aiProviderKeySet({
      profileId: settingsStore.providerStatus.activeProfile.id,
      apiKey: settingsStore.providerKeyDraft
    });
    settingsStore.providerStatus = response.data;
    settingsStore.providerKeyDraft = '';
    const settingsResponse = await settingsGet();
    applySettingsState(settingsResponse.data);
  } catch (error) {
    settingsStore.error = normalizeAppError(error);
  } finally {
    settingsStore.saving = false;
  }
}

export async function clearProviderKey(): Promise<void> {
  if (!settingsStore.providerStatus) {
    return;
  }

  settingsStore.saving = true;
  settingsStore.error = undefined;

  try {
    const response = await aiProviderKeyUnset({
      profileId: settingsStore.providerStatus.activeProfile.id
    });
    settingsStore.providerStatus = response.data;
    settingsStore.providerKeyDraft = '';
    const settingsResponse = await settingsGet();
    applySettingsState(settingsResponse.data);
  } catch (error) {
    settingsStore.error = normalizeAppError(error);
  } finally {
    settingsStore.saving = false;
  }
}

function applySettingsState(state: SettingsState): void {
  settingsStore.state = state;
  settingsStore.draft = toDraft(state);
  settingsStore.source = commandSource();
  setLocale(state.settings.locale);
}

function toDraft(state: SettingsState): SettingsDraft {
  return {
    locale: state.settings.locale,
    networkEnabled: state.settings.networkEnabled,
    manualSyncOnly: state.settings.manualSyncOnly,
    aiExplainEnabled: state.settings.aiExplainEnabled,
    cacheTtlMinutes: state.settings.cacheTtlMinutes,
    safeOutputPolicy: state.settings.safeOutputPolicy
  };
}

function commandSource(): 'tauri' | 'browserPreview' {
  return hasTauriIpc() ? 'tauri' : 'browserPreview';
}

function normalizeAppError(error: unknown): AppError {
  if (typeof error === 'object' && error !== null && 'code' in error && 'message' in error) {
    return error as AppError;
  }

  return {
    code: 'SETTINGS_COMMAND_FAILED',
    message: 'The settings command failed before returning a typed error.',
    retryable: true,
    remediation: 'Retry after the app finishes starting.'
  };
}
