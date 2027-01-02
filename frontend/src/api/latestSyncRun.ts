// The client of GET /api/sync-runs?only=latest-sync-run, typed with the types generated from Rust. It must not contain anything about other routes.
import { askBackEnd } from "./askBackEnd";
import type { SyncRun } from "./generated/SyncRun";
import { HttpMethod } from "./HttpMethod";

/** The sync run that started last, whatever its state; null when no run ever started. */
export function fetchLatestSyncRun(): Promise<SyncRun | null> {
  return askBackEnd(HttpMethod.GET, "/api/sync-runs?only=latest-sync-run");
}
