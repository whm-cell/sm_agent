import { hasTauriIpc, settingsGet, settingsReset, settingsUpdate } from '$lib/api/commands';
import type { AppError, SafeOutputPolicy, SettingsState } from '$lib/types/ipc';

type SettingsDraft = {
  networkEnabled: boolean;
  manualSyncOnly: boolean;
  aiExplainEnabled: boolean;
  cacheTtlMinutes: number;
  safeOutputPolicy: SafeOutputPolicy;
};

type SettingsStoreState = {
  state?: SettingsState;
  draft?: SettingsDraft;
  loading: boolean;
  saving: boolean;
  error?: AppError;
  source: 'tauri' | 'browserPreview';
};

export const settingsStore = $state<SettingsStoreState>({
  loading: false,
  saving: false,
  source: 'browserPreview'
});

export async function loadSettings(): Promise<void> {
  settingsStore.loading = true;
  settingsStore.error = undefined;

  try {
    const response = await settingsGet();
    settingsStore.state = response.data;
    settingsStore.draft = toDraft(response.data);
    settingsStore.source = commandSource();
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
    settingsStore.state = response.data;
    settingsStore.draft = toDraft(response.data);
    settingsStore.source = commandSource();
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
    settingsStore.state = response.data;
    settingsStore.draft = toDraft(response.data);
    settingsStore.source = commandSource();
  } catch (error) {
    settingsStore.error = normalizeAppError(error);
  } finally {
    settingsStore.saving = false;
  }
}

function toDraft(state: SettingsState): SettingsDraft {
  return {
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
