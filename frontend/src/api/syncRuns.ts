// The client of POST /api/sync-runs, typed with the types generated from Rust. It must not contain anything about other routes.
import { askBackEnd, FailedAnswerError } from "./askBackEnd";
import type { SyncRun } from "./generated/SyncRun";
import type { SyncRunRefusal } from "./generated/SyncRunRefusal";
import { HttpMethod } from "./HttpMethod";

const REFUSED_STATUS: number = 409;

/** Starts a run in the background; when one is already running, returns that one. Throws when none runs in the end. */
export async function startSyncRun(): Promise<SyncRun> {
  try {
    return await askBackEnd<SyncRun>(HttpMethod.POST, "/api/sync-runs");
  } catch (error) {
    if (error instanceof FailedAnswerError && error.status === REFUSED_STATUS) {
      const { running_sync_run: runningSyncRun }: SyncRunRefusal = error.answer as SyncRunRefusal;
      if (runningSyncRun !== null) {
        return runningSyncRun;
      }
    }
    throw error;
  }
}
