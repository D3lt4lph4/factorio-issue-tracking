// The latest sync run and the last succeeded one as the back end reports them, the message to show when a run cannot start or failed, and the polling while a run is running.
import { ref } from "vue";
import { fetchSyncStatus, startSync } from "../api/sync";
import type { SyncRun } from "../api/generated/SyncRun";
import type { SyncStatus } from "../api/generated/SyncStatus";

export const latestRun = ref<SyncRun | null>(null);
/** When the last succeeded run ended, even when a later run failed. */
export const lastSucceededAt = ref<string | null>(null);
/** The back end's words when a run could not start or failed. */
export const syncProblem = ref<string | null>(null);

const POLL_MS = 2000;
let pollTimer: ReturnType<typeof setTimeout> | null = null;

function rememberStatus(status: SyncStatus): void {
  remember(status.latest);
  if (status.last_succeeded?.finished_at) {
    lastSucceededAt.value = status.last_succeeded.finished_at;
  }
}

function remember(run: SyncRun | null): void {
  latestRun.value = run;
  if (run?.state === "succeeded" && run.finished_at) {
    lastSucceededAt.value = run.finished_at;
  }
  if (run?.state === "failed") {
    syncProblem.value = run.error_message ?? "The sync failed.";
  }
}

function message(caught: unknown): string {
  return caught instanceof Error ? caught.message : String(caught);
}

/** Polls until the run is no longer running, then calls `onSucceeded` if it succeeded. */
function followRun(onSucceeded: () => void): void {
  if (pollTimer !== null || latestRun.value?.state !== "running") {
    return;
  }
  pollTimer = setTimeout(async () => {
    pollTimer = null;
    try {
      rememberStatus(await fetchSyncStatus());
    } catch (caught) {
      syncProblem.value = message(caught);
      return;
    }
    if (latestRun.value?.state === "running") {
      followRun(onSucceeded);
    } else if (latestRun.value?.state === "succeeded") {
      onSucceeded();
    }
  }, POLL_MS);
}

/** Reads the latest run; follows it when one is running (for example the sync at back end start-up). */
export async function loadLatestRun(onSucceeded: () => void): Promise<void> {
  try {
    rememberStatus(await fetchSyncStatus());
    followRun(onSucceeded);
  } catch (caught) {
    syncProblem.value = message(caught);
  }
}

export async function startRun(onSucceeded: () => void): Promise<void> {
  syncProblem.value = null;
  try {
    remember(await startSync());
    followRun(onSucceeded);
  } catch (caught) {
    syncProblem.value = message(caught);
  }
}

export function stopFollowing(): void {
  if (pollTimer !== null) {
    clearTimeout(pollTimer);
    pollTimer = null;
  }
}
