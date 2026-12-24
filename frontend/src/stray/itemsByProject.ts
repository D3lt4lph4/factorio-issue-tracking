// The items of an ore patch as its panel lists them: under the project each comes from.
import type { StrayItem } from "../api/generated/StrayItem";

export interface ProjectItems {
  /** The project's full path, for example "acme/product/mobile/app". */
  project: string;
  /** In the order they were given. */
  items: StrayItem[];
}

/** The project holding the most items first, then by path. */
export function itemsByProject(items: StrayItem[]): ProjectItems[] {
  const byProject = new Map<string, StrayItem[]>();
  for (const item of items) {
    const strayItemsOfProject = byProject.get(item.project_path);
    if (strayItemsOfProject) {
      strayItemsOfProject.push(item);
    } else {
      byProject.set(item.project_path, [item]);
    }
  }
  return [...byProject]
    .map(([project, strayItemsOfProject]) => ({ project, items: strayItemsOfProject }))
    .sort(mostItemsFirstThenByPath);
}

function mostItemsFirstThenByPath(a: ProjectItems, b: ProjectItems): number {
  if (a.items.length !== b.items.length) {
    return b.items.length - a.items.length;
  }
  return a.project.localeCompare(b.project);
}
