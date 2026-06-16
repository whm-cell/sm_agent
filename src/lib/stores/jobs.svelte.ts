import { listen } from '@tauri-apps/api/event';
import {
  hasTauriIpc,
  healthCheck,
  healthCheckMany,
  jobsCancel,
  jobsHistory,
  versionCheck,
  versionCheckMany
} from '$lib/api/commands';
import type {
  AppError,
  JobCancelState,
  JobHistoryState,
  JobRunState,
  JobStreamEvent
} from '$lib/types/ipc';

const JOB_EVENT_NAME = 'mcp-job-event';

type JobsState = {
  lastRun?: JobRunState;
  lastCancel?: JobCancelState;
  history?: JobHistoryState;
  historyItemId?: string;
  activeJobId?: string;
  streamEvents: JobRunState['events'];
  loading: boolean;
  streaming: boolean;
  cancelling: boolean;
  historyLoading: boolean;
  error?: AppError;
};

export const jobsState = $state<JobsState>({
  streamEvents: [],
  loading: false,
  streaming: false,
  cancelling: false,
  historyLoading: false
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
  jobsState.cancelling = true;
  jobsState.error = undefined;

  try {
    const response = await jobsCancel({ jobId });
    jobsState.lastCancel = response.data;
    jobsState.streamEvents = [...jobsState.streamEvents, response.data.event];
  } catch (error) {
    jobsState.error = normalizeAppError(error);
  } finally {
    jobsState.cancelling = false;
  }
}

export async function loadJobHistory(itemId: string, limit = 10): Promise<void> {
  jobsState.historyLoading = true;
  jobsState.historyItemId = itemId;
  jobsState.error = undefined;

  try {
    const response = await jobsHistory({ itemId, limit });
    jobsState.history = response.data;
  } catch (error) {
    jobsState.error = normalizeAppError(error);
  } finally {
    jobsState.historyLoading = false;
  }
}

async function runJob(action: () => Promise<{ data: JobRunState }>): Promise<void> {
  jobsState.loading = true;
  jobsState.streaming = false;
  jobsState.cancelling = false;
  jobsState.activeJobId = undefined;
  jobsState.streamEvents = [];
  jobsState.error = undefined;
  const unlisten = hasTauriIpc() ? await listenForJobEvents() : undefined;

  try {
    const response = await action();
    jobsState.lastRun = response.data;
    jobsState.streamEvents = response.data.events;
  } catch (error) {
    jobsState.error = normalizeAppError(error);
  } finally {
    unlisten?.();
    jobsState.loading = false;
    jobsState.streaming = false;
    jobsState.activeJobId = undefined;
  }
}

async function listenForJobEvents(): Promise<(() => void) | undefined> {
  return listen<JobStreamEvent>(JOB_EVENT_NAME, (message) => {
    const event = message.payload.event;
    jobsState.streaming = true;
    jobsState.activeJobId = event.jobId;
    jobsState.streamEvents = [...jobsState.streamEvents, event].slice(-100);
  });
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
