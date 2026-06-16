import { dashboardSummary } from '$lib/api/commands';
import type { AppError, DashboardSummary } from '$lib/types/ipc';

type DashboardState = {
  summary?: DashboardSummary;
  loading: boolean;
  error?: AppError;
  source: 'tauri' | 'browserPreview';
};

export const dashboardState = $state<DashboardState>({
  loading: false,
  source: 'browserPreview'
});

export async function loadDashboardSummary(): Promise<void> {
  dashboardState.loading = true;
  dashboardState.error = undefined;

  try {
    const response = await dashboardSummary();
    dashboardState.summary = response.data;
    dashboardState.source = response.sideEffect === 'readOnlyMock' ? 'browserPreview' : 'tauri';
  } catch (error) {
    dashboardState.error = normalizeAppError(error);
  } finally {
    dashboardState.loading = false;
  }
}

function normalizeAppError(error: unknown): AppError {
  if (typeof error === 'object' && error !== null && 'code' in error && 'message' in error) {
    return error as AppError;
  }

  return {
    code: 'COMMAND_FAILED',
    message: 'The dashboard command failed before returning a typed error.',
    retryable: true,
    remediation: 'Retry from the dashboard toolbar after the app finishes starting.'
  };
}
