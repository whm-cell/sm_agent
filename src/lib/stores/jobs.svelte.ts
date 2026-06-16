import {
  healthCheck,
  healthCheckMany,
  jobsCancel,
  versionCheck,
  versionCheckMany
} from '$lib/api/commands';
import type { AppError, JobCancelState, JobRunState } from '$lib/types/ipc';

type JobsState = {
  lastRun?: JobRunState;
  lastCancel?: JobCancelState;
  loading: boolean;
  error?: AppError;
};

export const jobsState = $state<JobsState>({
  loading: false
});

export async function runHealthCheck(itemId: string): Promise<void> {
  await runJob(() => healthCheck({ itemId }));
}

export async function runHealthCheckMany(itemIds: string[]): Promise<void> {
  await runJob(() => healthCheckMany({ itemIds }));
}

export async function runVersionCheck(itemId: string): Promise<void> {
  await runJob(() => versionCheck({ itemId }));
}

export async function runVersionCheckMany(itemIds: string[]): Promise<void> {
  await runJob(() => versionCheckMany({ itemIds }));
}

export async function cancelJob(jobId: string): Promise<void> {
  jobsState.loading = true;
  jobsState.error = undefined;

  try {
    const response = await jobsCancel({ jobId });
    jobsState.lastCancel = response.data;
  } catch (error) {
    jobsState.error = normalizeAppError(error);
  } finally {
    jobsState.loading = false;
  }
}

async function runJob(action: () => Promise<{ data: JobRunState }>): Promise<void> {
  jobsState.loading = true;
  jobsState.error = undefined;

  try {
    const response = await action();
    jobsState.lastRun = response.data;
  } catch (error) {
    jobsState.error = normalizeAppError(error);
  } finally {
    jobsState.loading = false;
  }
}

function normalizeAppError(error: unknown): AppError {
  if (typeof error === 'object' && error !== null && 'code' in error && 'message' in error) {
    return error as AppError;
  }

  return {
    code: 'JOB_COMMAND_FAILED',
    message: 'The job command failed before returning a typed error.',
    retryable: true,
    remediation: 'Retry after the app finishes starting.'
  };
}
