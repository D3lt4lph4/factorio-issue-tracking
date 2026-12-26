import { describe, expect, it } from "vitest";
import type { StrayWorkItem } from "../api/generated/StrayWorkItem";
import { madeUpStrayWorkItem } from "./fixtures/strayWorkItem";
import { workItemsByProject, type ProjectWorkItems } from "./workItemsByProject";

function strayWorkItem(id: number, project: string): StrayWorkItem {
  return madeUpStrayWorkItem(id, { project_path: project });
}

const idsByProject = (strayWorkItems: StrayWorkItem[]): (string | number[])[][] =>
  workItemsByProject(strayWorkItems).map((group: ProjectWorkItems): (string | number[])[] => [group.projectPath, group.strayWorkItems.map((strayWorkItem: StrayWorkItem): number => strayWorkItem.work_item_id)]);

describe("the work items of an ore patch under their project", (): void => {
  it("puts the project holding the most work items first, then by path", (): void => {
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

  it("keeps the order of the work items inside a project", (): void => {
    const strayWorkItems: StrayWorkItem[] = [strayWorkItem(7, "acme/app"), strayWorkItem(3, "acme/app"), strayWorkItem(5, "acme/app")];
    expect(idsByProject(strayWorkItems)).toEqual([["acme/app", [7, 3, 5]]]);
  });

  it("gives nothing for no work item", (): void => {
    expect(workItemsByProject([])).toEqual([]);
  });
});
