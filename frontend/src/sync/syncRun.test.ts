import { afterEach, expect, it, vi } from "vitest";
import type { SyncRun } from "../api/generated/SyncRun";
import { SyncRunState } from "../api/servedList/SyncRunState";
import { lastSucceededAt, latestSyncRun, loadLatestRun, syncProblem } from "./syncRun";

const FAILURE_MESSAGE: string = "GitLab cannot be reached";
const succeededSyncRun: SyncRun = {
  id: 1,
  state: SyncRunState.Succeeded,
  started_at: "2026-12-29T08:00:00Z",
  finished_at: "2026-12-29T08:01:00Z",
  error_message: null,
  counts: { work_item_count: 1, label_change_count: 0, merge_request_count: 0 },
};
const failedSyncRun: SyncRun = {
  id: 2,
  state: SyncRunState.Failed,
  started_at: "2026-12-30T08:00:00Z",
  finished_at: "2026-12-30T08:01:00Z",
  error_message: FAILURE_MESSAGE,
  counts: null,
};

/** Makes the back end answer with these two sync runs, each at its address. */
function backEndAnswers(latest: SyncRun | null, lastSucceeded: SyncRun | null): void {
  const syncRunOfAddress: Map<string, SyncRun | null> = new Map([
    ["/api/sync-runs?only=latest-sync-run", latest],
    ["/api/sync-runs?only=last-succeeded-sync-run", lastSucceeded],
  ]);
  vi.stubGlobal("fetch", async (address: string): Promise<Response> => {
    if (!syncRunOfAddress.has(address)) {
      throw new Error(`no answer is prepared for ${address}`);
    }
    return Response.json(syncRunOfAddress.get(address));
  });
}

function ignoreSuccess(): void {}

afterEach((): void => {
  vi.unstubAllGlobals();
  latestSyncRun.value = null;
  lastSucceededAt.value = null;
  syncProblem.value = null;
});

it("shows why the latest run failed beside when the last succeeded one ended", async (): Promise<void> => {
  backEndAnswers(failedSyncRun, succeededSyncRun);
  await loadLatestRun(ignoreSuccess);
  expect(latestSyncRun.value).toEqual(failedSyncRun);
  expect(syncProblem.value).toBe(FAILURE_MESSAGE);
  expect(lastSucceededAt.value).toBe(succeededSyncRun.finished_at);
});

it("shows no run and no problem when no sync ever ran", async (): Promise<void> => {
  backEndAnswers(null, null);
  await loadLatestRun(ignoreSuccess);
  expect(latestSyncRun.value).toBeNull();
  expect(lastSucceededAt.value).toBeNull();
  expect(syncProblem.value).toBeNull();
});
