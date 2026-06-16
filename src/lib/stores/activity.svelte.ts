import { activityGet, activityList, hasTauriIpc } from '$lib/api/commands';
import type { ActivitySummary, AppError, JobDetailState } from '$lib/types/ipc';

type ActivityStoreState = {
  activity: ActivitySummary[];
  selectedJob?: JobDetailState;
  loading: boolean;
  detailLoading: boolean;
  error?: AppError;
  source: 'tauri' | 'browserPreview';
};

export const activityStore = $state<ActivityStoreState>({
  activity: [],
  loading: false,
  detailLoading: false,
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

export async function loadActivityJob(jobId: string): Promise<void> {
  activityStore.detailLoading = true;
  activityStore.error = undefined;

  try {
    const response = await activityGet({ jobId });
    activityStore.selectedJob = response.data;
    activityStore.source = hasTauriIpc() ? 'tauri' : 'browserPreview';
  } catch (error) {
    activityStore.error = normalizeAppError(error);
  } finally {
    activityStore.detailLoading = false;
  }
}

export function clearActivityJob(): void {
  activityStore.selectedJob = undefined;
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
