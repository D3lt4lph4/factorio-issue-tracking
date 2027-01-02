// The client of GET /api/sync-runs?only=last-succeeded-sync-run, typed with the types generated from Rust. It must not contain anything about other routes.
import { askBackEnd } from "./askBackEnd";
import type { SyncRun } from "./generated/SyncRun";
import { HttpMethod } from "./HttpMethod";

/** The sync run that started last among those that succeeded; null when no run succeeded. */
export function fetchLastSucceededSyncRun(): Promise<SyncRun | null> {
  return askBackEnd(HttpMethod.GET, "/api/sync-runs?only=last-succeeded-sync-run");
}
