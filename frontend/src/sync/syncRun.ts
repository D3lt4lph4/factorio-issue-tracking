// The latest sync run and the last succeeded one as the back end reports them, the message to show when a run cannot start or failed, and the polling while a run is running.
import { type Ref, ref } from "vue";
import { SyncRunState } from "../api/servedList/SyncRunState";
import { fetchLastSucceededSyncRun } from "../api/lastSucceededSyncRun";
import { fetchLatestSyncRun } from "../api/latestSyncRun";
import { startSyncRun } from "../api/syncRuns";
import type { SyncRun } from "../api/generated/SyncRun";
import { errorMessage } from "../errorMessage";

export const latestSyncRun: Ref<SyncRun | null> = ref(null);
/** When the last succeeded run ended, even when a later run failed. */
export const lastSucceededAt: Ref<string | null> = ref(null);
/** The back end's words when a run could not start or failed. */
export const syncProblem: Ref<string | null> = ref(null);

const POLL_MS: number = 2000;
let pollTimer: ReturnType<typeof setTimeout> | null = null;

/** Reads the latest run, then the last succeeded one: asked for in this order, the second is never older than a latest run that succeeded. */
async function readSyncRuns(): Promise<void> {
  const readLatestSyncRun: SyncRun | null = await fetchLatestSyncRun();
  const readLastSucceededSyncRun: SyncRun | null = await fetchLastSucceededSyncRun();
  remember(readLatestSyncRun);
  if (readLastSucceededSyncRun?.finished_at) {
    lastSucceededAt.value = readLastSucceededSyncRun.finished_at;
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
      await readSyncRuns();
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
    await readSyncRuns();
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
