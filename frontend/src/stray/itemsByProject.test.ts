import { describe, expect, it } from "vitest";
import type { StrayItem } from "../api/generated/StrayItem";
import { itemsByProject } from "./itemsByProject";

function item(id: number, project: string): StrayItem {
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

const idsByProject = (items: StrayItem[]) =>
  itemsByProject(items).map((group) => [group.project, group.items.map((entry) => entry.work_item_id)]);

describe("the items of an ore patch under their project", () => {
  it("puts the project holding the most items first, then by path", () => {
    const items = [
      item(1, "acme/product/mobile/proxy"),
      item(2, "acme/product/mobile/app"),
      item(3, "acme/product/mobile/ops"),
      item(4, "acme/product/mobile/app"),
    ];
    expect(idsByProject(items)).toEqual([
      ["acme/product/mobile/app", [2, 4]],
      ["acme/product/mobile/ops", [3]],
      ["acme/product/mobile/proxy", [1]],
    ]);
  });

  it("keeps the order of the items inside a project", () => {
    const items = [item(7, "acme/app"), item(3, "acme/app"), item(5, "acme/app")];
    expect(idsByProject(items)).toEqual([["acme/app", [7, 3, 5]]]);
  });

  it("gives nothing for no item", () => {
    expect(itemsByProject([])).toEqual([]);
  });
});
