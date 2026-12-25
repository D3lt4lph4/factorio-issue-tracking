import { describe, expect, it } from "vitest";
import type { StrayItem } from "../api/generated/StrayItem";
import { itemsByProject } from "./itemsByProject";

function strayItem(id: number, project: string): StrayItem {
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

const idsByProject = (strayItems: StrayItem[]) =>
  itemsByProject(strayItems).map((group) => [group.project, group.strayItems.map((strayItem) => strayItem.work_item_id)]);

describe("the items of an ore patch under their project", () => {
  it("puts the project holding the most items first, then by path", () => {
    const strayItems = [
      strayItem(1, "acme/product/mobile/proxy"),
      strayItem(2, "acme/product/mobile/app"),
      strayItem(3, "acme/product/mobile/ops"),
      strayItem(4, "acme/product/mobile/app"),
    ];
    expect(idsByProject(strayItems)).toEqual([
      ["acme/product/mobile/app", [2, 4]],
      ["acme/product/mobile/ops", [3]],
      ["acme/product/mobile/proxy", [1]],
    ]);
  });

  it("keeps the order of the items inside a project", () => {
    const strayItems = [strayItem(7, "acme/app"), strayItem(3, "acme/app"), strayItem(5, "acme/app")];
    expect(idsByProject(strayItems)).toEqual([["acme/app", [7, 3, 5]]]);
  });

  it("gives nothing for no item", () => {
    expect(itemsByProject([])).toEqual([]);
  });
});
