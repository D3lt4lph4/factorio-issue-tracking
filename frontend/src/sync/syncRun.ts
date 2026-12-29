// The latest sync run and the last succeeded one as the back end reports them, the message to show when a run cannot start or failed, and the polling while a run is running.
import { type Ref, ref } from "vue";
import { SyncRunState } from "../api/servedList/SyncRunState";
import { startSyncRun } from "../api/syncRuns";
import { fetchSyncStatus } from "../api/syncStatus";
import type { SyncRun } from "../api/generated/SyncRun";
import type { SyncStatus } from "../api/generated/SyncStatus";
import { errorMessage } from "../errorMessage";

export const latestSyncRun: Ref<SyncRun | null> = ref(null);
/** When the last succeeded run ended, even when a later run failed. */
export const lastSucceededAt: Ref<string | null> = ref(null);
/** The back end's words when a run could not start or failed. */
export const syncProblem: Ref<string | null> = ref(null);

const POLL_MS: number = 2000;
let pollTimer: ReturnType<typeof setTimeout> | null = null;

function rememberStatus(syncStatus: SyncStatus): void {
  remember(syncStatus.latest_sync_run);
  if (syncStatus.last_succeeded_sync_run?.finished_at) {
    lastSucceededAt.value = syncStatus.last_succeeded_sync_run.finished_at;
  }
}

function remember(syncRun: SyncRun | null): void {
  latestSyncRun.value = syncRun;
  if (syncRun?.state === SyncRunState.Succeeded && syncRun.finished_at) {
    lastSucceededAt.value = syncRun.finished_at;
  }
  if (syncRun?.state === SyncRunState.Failed) {
    syncProblem.value = syncRun.error_message ?? "The sync failed.";
  }
}

/** Polls until the run is no longer running, then calls `onSucceeded` if it succeeded. */
function followRun(onSucceeded: () => void): void {
  if (pollTimer !== null || latestSyncRun.value?.state !== SyncRunState.Running) {
    return;
  }
  pollTimer = setTimeout(async (): Promise<void> => {
    pollTimer = null;
    try {
      rememberStatus(await fetchSyncStatus());
    } catch (error) {
      syncProblem.value = errorMessage(error);
      return;
    }
    if (latestSyncRun.value?.state === SyncRunState.Running) {
      followRun(onSucceeded);
    } else if (latestSyncRun.value?.state === SyncRunState.Succeeded) {
      onSucceeded();
    }
  }, POLL_MS);
}

/** Reads the latest run; follows it when one is running. */
export async function loadLatestRun(onSucceeded: () => void): Promise<void> {
  try {
    rememberStatus(await fetchSyncStatus());
    followRun(onSucceeded);
  } catch (error) {
    syncProblem.value = errorMessage(error);
  }
}

export async function startRun(onSucceeded: () => void): Promise<void> {
  syncProblem.value = null;
  try {
    remember(await startSyncRun());
    followRun(onSucceeded);
  } catch (error) {
    syncProblem.value = errorMessage(error);
  }
}

export function stopFollowing(): void {
  if (pollTimer !== null) {
    clearTimeout(pollTimer);
    pollTimer = null;
  }
}
