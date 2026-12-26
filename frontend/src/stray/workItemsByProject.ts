// The items of an ore patch as its panel lists them: under the project each comes from.
import type { StrayWorkItem } from "../api/generated/StrayWorkItem";

export interface ProjectWorkItems {
  /** The project's full path, for example "acme/product/mobile/app". */
  projectPath: string;
  /** In the order they were given. */
  strayWorkItems: StrayWorkItem[];
}

/** The project holding the most items first, then by path. */
export function workItemsByProject(strayWorkItems: StrayWorkItem[]): ProjectWorkItems[] {
  const strayWorkItemsByProject: Map<string, StrayWorkItem[]> = new Map();
  for (const strayWorkItem of strayWorkItems) {
    const strayWorkItemsOfProject: StrayWorkItem[] | undefined = strayWorkItemsByProject.get(strayWorkItem.project_path);
    if (strayWorkItemsOfProject) {
      strayWorkItemsOfProject.push(strayWorkItem);
    } else {
      strayWorkItemsByProject.set(strayWorkItem.project_path, [strayWorkItem]);
    }
  }
  return [...strayWorkItemsByProject]
    .map(([projectPath, strayWorkItemsOfProject]: [string, StrayWorkItem[]]) => ({ projectPath, strayWorkItems: strayWorkItemsOfProject }))
    .sort(mostWorkItemsFirstThenByPath);
}

function mostWorkItemsFirstThenByPath(projectWorkItems: ProjectWorkItems, otherProjectWorkItems: ProjectWorkItems): number {
  if (projectWorkItems.strayWorkItems.length !== otherProjectWorkItems.strayWorkItems.length) {
    return otherProjectWorkItems.strayWorkItems.length - projectWorkItems.strayWorkItems.length;
  }
  return projectWorkItems.projectPath.localeCompare(otherProjectWorkItems.projectPath);
}
