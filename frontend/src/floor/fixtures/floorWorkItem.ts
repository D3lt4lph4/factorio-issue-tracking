import type { FloorWorkItem } from "../../api/generated/FloorWorkItem";
import { AgeTone } from "../../api/servedList/AgeTone";
import { WorkItemDeadlineStatus } from "../../api/servedList/WorkItemDeadlineStatus";
import { WorkItemPlace } from "../../api/servedList/WorkItemPlace";

/** A made-up work item in work at a station, in time: nobody assigned, of no feature and no client, without merge request, unless the test says otherwise. */
export function madeUpFloorWorkItem(workItemId: number, saidByTest: Partial<FloorWorkItem> = {}): FloorWorkItem {
  return {
    work_item_id: workItemId,
    iid: workItemId,
    project_path: "group/project",
    title: `Item ${workItemId}`,
    web_url: "https://gitlab.example/item",
    assignees: [],
    feature_ids: [],
    client_key: null,
    days_in_step: 1,
    expected_days: 2,
    age_tone: AgeTone.Within,
    work_item_deadline_status: WorkItemDeadlineStatus.NoDeadline,
    work_item_warnings: [],
    work_item_place: WorkItemPlace.InWork,
    work_item_merge_requests: [],
    ...saidByTest,
  };
}
