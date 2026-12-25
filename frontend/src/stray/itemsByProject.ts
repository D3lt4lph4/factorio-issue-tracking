// The items of an ore patch as its panel lists them: under the project each comes from.
import type { StrayItem } from "../api/generated/StrayItem";

export interface ProjectItems {
  /** The project's full path, for example "acme/product/mobile/app". */
  project: string;
  /** In the order they were given. */
  strayItems: StrayItem[];
}

/** The project holding the most items first, then by path. */
export function itemsByProject(strayItems: StrayItem[]): ProjectItems[] {
  const strayItemsByProject = new Map<string, StrayItem[]>();
  for (const strayItem of strayItems) {
    const strayItemsOfProject = strayItemsByProject.get(strayItem.project_path);
    if (strayItemsOfProject) {
      strayItemsOfProject.push(strayItem);
    } else {
      strayItemsByProject.set(strayItem.project_path, [strayItem]);
    }
  }
  return [...strayItemsByProject]
    .map(([project, strayItemsOfProject]) => ({ project, strayItems: strayItemsOfProject }))
    .sort(mostItemsFirstThenByPath);
}

function mostItemsFirstThenByPath(projectItems: ProjectItems, otherProjectItems: ProjectItems): number {
  if (projectItems.strayItems.length !== otherProjectItems.strayItems.length) {
    return otherProjectItems.strayItems.length - projectItems.strayItems.length;
  }
  return projectItems.project.localeCompare(otherProjectItems.project);
}
