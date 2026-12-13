// The clients of GET /api/sync (latest run) and POST /api/sync (start a run). It must not contain anything about other routes.
import type { SyncRun } from "./generated/SyncRun";

/** The latest sync run, or null when none ran yet. */
export async function fetchLatestSync(): Promise<SyncRun | null> {
  const response = await fetch("/api/sync");
  if (!response.ok) {
    throw new Error(`GET /api/sync answered ${response.status}`);
  }
  return (await response.json()) as SyncRun | null;
}

/** Starts a run in the background; when one is already running, returns that one. Throws the server's message (for example "GitLab is not configured"). */
export async function startSync(): Promise<SyncRun> {
  const response = await fetch("/api/sync", { method: "POST" });
  if (!response.ok) {
    const body = (await response.json().catch(() => null)) as { error?: string } | null;
    throw new Error(body?.error ?? `POST /api/sync answered ${response.status}`);
  }
  return (await response.json()) as SyncRun;
}
