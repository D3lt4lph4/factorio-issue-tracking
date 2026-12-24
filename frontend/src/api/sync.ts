// The clients of GET /api/sync (latest and last succeeded run) and POST /api/sync (start a run). It must not contain anything about other routes.
import { askBackEnd } from "./askBackEnd";
import type { SyncRun } from "./generated/SyncRun";
import type { SyncStatus } from "./generated/SyncStatus";

/** The latest sync run and the last succeeded one, each null when there is none. */
export function fetchSyncStatus(): Promise<SyncStatus> {
  return askBackEnd("GET", "/api/sync");
}

/** Starts a run in the background; when one is already running, returns that one. */
export function startSync(): Promise<SyncRun> {
  return askBackEnd("POST", "/api/sync");
}
