// The client of GET /api/sync-status, typed with the types generated from Rust. It must not contain anything about other routes.
import { askBackEnd } from "./askBackEnd";
import type { SyncStatus } from "./generated/SyncStatus";
import { HttpMethod } from "./HttpMethod";

/** The latest sync run and the last succeeded one, each null when there is none. */
export function fetchSyncStatus(): Promise<SyncStatus> {
  return askBackEnd(HttpMethod.GET, "/api/sync-status");
}
