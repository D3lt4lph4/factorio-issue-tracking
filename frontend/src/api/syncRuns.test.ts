import { type Mock, afterEach, describe, expect, it, vi } from "vitest";
import type { SyncRun } from "./generated/SyncRun";
import type { SyncRunRefusal } from "./generated/SyncRunRefusal";
import { HttpMethod } from "./HttpMethod";
import { SyncRunState } from "./servedList/SyncRunState";
import { startSyncRun } from "./syncRuns";

const CREATED_STATUS: number = 201;
const CONFLICT_STATUS: number = 409;

const runningSyncRun: SyncRun = { id: 7, state: SyncRunState.Running, started_at: "2026-12-29T08:00:00Z", finished_at: null, error_message: null, counts: null };

function stubFetch(response: Response): Mock<() => Promise<Response>> {
  const fetchStub: Mock<() => Promise<Response>> = vi.fn(async (): Promise<Response> => response);
  vi.stubGlobal("fetch", fetchStub);
  return fetchStub;
}

function stubRefusal(syncRunRefusal: SyncRunRefusal): void {
  stubFetch(Response.json(syncRunRefusal, { status: CONFLICT_STATUS }));
}

afterEach((): void => {
  vi.unstubAllGlobals();
});

describe("startSyncRun", (): void => {
  it("returns the run that the back end created", async (): Promise<void> => {
    const fetchStub: Mock<() => Promise<Response>> = stubFetch(Response.json(runningSyncRun, { status: CREATED_STATUS }));
    expect(await startSyncRun()).toEqual(runningSyncRun);
    expect(fetchStub).toHaveBeenCalledExactlyOnceWith("/api/sync-runs", { method: HttpMethod.POST });
  });

  it("returns the run already running when the back end refuses another beside it", async (): Promise<void> => {
    stubRefusal({ error_message: "A sync run is already running.", running_sync_run: runningSyncRun });
    expect(await startSyncRun()).toEqual(runningSyncRun);
  });

  it("throws the back end's message when no run can start", async (): Promise<void> => {
    stubRefusal({ error_message: "GitLab is not configured", running_sync_run: null });
    await expect(startSyncRun()).rejects.toThrow("GitLab is not configured");
  });
});
