import { describe, expect, it } from "vitest";
import type { StrayWorkItem } from "../api/generated/StrayWorkItem";
import { workItemsByProject } from "./workItemsByProject";

function strayWorkItem(id: number, project: string): StrayWorkItem {
  return {
    work_item_id: id,
    iid: id,
    project_path: project,
    title: `Item ${id}`,
    web_url: `https://gitlab.example/${project}/-/issues/${id}`,
    assignees: [],
    feature_ids: [],
    client_key: null,
    labels: [],
    updated_at: "2026-11-03T09:30:00Z",
  };
}

const idsByProject = (strayWorkItems: StrayWorkItem[]): (string | number[])[][] =>
  workItemsByProject(strayWorkItems).map((group) => [group.project, group.strayWorkItems.map((strayWorkItem) => strayWorkItem.work_item_id)]);

describe("the work items of an ore patch under their project", () => {
  it("puts the project holding the most work items first, then by path", () => {
    const strayWorkItems: StrayWorkItem[] = [
      strayWorkItem(1, "acme/product/mobile/proxy"),
      strayWorkItem(2, "acme/product/mobile/app"),
      strayWorkItem(3, "acme/product/mobile/ops"),
      strayWorkItem(4, "acme/product/mobile/app"),
    ];
    expect(idsByProject(strayWorkItems)).toEqual([
      ["acme/product/mobile/app", [2, 4]],
      ["acme/product/mobile/ops", [3]],
      ["acme/product/mobile/proxy", [1]],
    ]);
  });

  it("keeps the order of the work items inside a project", () => {
    const strayWorkItems: StrayWorkItem[] = [strayWorkItem(7, "acme/app"), strayWorkItem(3, "acme/app"), strayWorkItem(5, "acme/app")];
    expect(idsByProject(strayWorkItems)).toEqual([["acme/app", [7, 3, 5]]]);
  });

  it("gives nothing for no work item", () => {
    expect(workItemsByProject([])).toEqual([]);
  });
});
