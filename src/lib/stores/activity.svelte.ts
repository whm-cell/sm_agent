import { activityList, hasTauriIpc } from '$lib/api/commands';
import type { ActivitySummary, AppError } from '$lib/types/ipc';

type ActivityStoreState = {
  activity: ActivitySummary[];
  loading: boolean;
  error?: AppError;
  source: 'tauri' | 'browserPreview';
};

export const activityStore = $state<ActivityStoreState>({
  activity: [],
  loading: false,
  source: 'browserPreview'
});

export async function loadActivity(): Promise<void> {
  activityStore.loading = true;
  activityStore.error = undefined;

  try {
    const response = await activityList();
    activityStore.activity = response.data;
    activityStore.source = hasTauriIpc() ? 'tauri' : 'browserPreview';
  } catch (error) {
    activityStore.error = normalizeAppError(error);
  } finally {
    activityStore.loading = false;
  }
}

function normalizeAppError(error: unknown): AppError {
  if (typeof error === 'object' && error !== null && 'code' in error && 'message' in error) {
    return error as AppError;
  }

  return {
    code: 'ACTIVITY_COMMAND_FAILED',
    message: 'The activity command failed before returning a typed error.',
    retryable: true,
    remediation: 'Retry after the app finishes starting.'
  };
}
