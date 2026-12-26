import type { StrayWorkItem } from "../../api/generated/StrayWorkItem";

/** A made-up work item on no station: nobody assigned, of no feature, no client and no label, unless the test says otherwise. */
export function madeUpStrayWorkItem(workItemId: number, saidByTest: Partial<StrayWorkItem> = {}): StrayWorkItem {
  return {
    work_item_id: workItemId,
    iid: workItemId,
    project_path: "group/project",
    title: `Item ${workItemId}`,
    web_url: "https://gitlab.example/item",
    assignees: [],
    feature_ids: [],
    client_key: null,
    labels: [],
    updated_at: "2026-11-03T09:00:00Z",
    ...saidByTest,
  };
}
