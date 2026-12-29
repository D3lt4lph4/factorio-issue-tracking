import { afterEach, expect, it } from "vitest";
import { createSSRApp } from "vue";
import { renderToString } from "vue/server-renderer";
import { SyncRunState } from "../api/servedList/SyncRunState";
import SyncControl from "./SyncControl.vue";
import { latestSyncRun } from "./syncRun";

afterEach((): void => {
  latestSyncRun.value = null;
});

it("lets the user ask for a sync while a run is noted as running, which may have been interrupted", async (): Promise<void> => {
  latestSyncRun.value = { id: 1, state: SyncRunState.Running, started_at: "2026-12-29T08:00:00Z", finished_at: null, error_message: null, counts: null };
  const controlHtml: string = await renderToString(createSSRApp(SyncControl));
  expect(controlHtml).toMatch(/<button(?![^>]*disabled)[^>]*>\s*Syncing…/);
});
