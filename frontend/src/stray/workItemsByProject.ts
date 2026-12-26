// The items of an ore patch as its panel lists them: under the project each comes from.
import type { StrayWorkItem } from "../api/generated/StrayWorkItem";

export interface ProjectWorkItems<ProjectWorkItem extends StrayWorkItem = StrayWorkItem> {
  /** The project's full path, for example "acme/product/mobile/app". */
  projectPath: string;
  /** In the order they were given. */
  strayWorkItems: ProjectWorkItem[];
}

/** The project holding the most items first, then by path. */
export function workItemsByProject<ProjectWorkItem extends StrayWorkItem>(strayWorkItems: ProjectWorkItem[]): ProjectWorkItems<ProjectWorkItem>[] {
  const strayWorkItemsByProject: Map<string, ProjectWorkItem[]> = new Map();
  for (const strayWorkItem of strayWorkItems) {
    const strayWorkItemsOfProject: ProjectWorkItem[] | undefined = strayWorkItemsByProject.get(strayWorkItem.project_path);
    if (strayWorkItemsOfProject) {
      strayWorkItemsOfProject.push(strayWorkItem);
    } else {
      strayWorkItemsByProject.set(strayWorkItem.project_path, [strayWorkItem]);
    }
  }
  return [...strayWorkItemsByProject]
    .map(([projectPath, strayWorkItemsOfProject]: [string, ProjectWorkItem[]]): ProjectWorkItems<ProjectWorkItem> => ({ projectPath, strayWorkItems: strayWorkItemsOfProject }))
    .sort(mostWorkItemsFirstThenByPath);
}

function mostWorkItemsFirstThenByPath(projectWorkItems: ProjectWorkItems, otherProjectWorkItems: ProjectWorkItems): number {
  if (projectWorkItems.strayWorkItems.length !== otherProjectWorkItems.strayWorkItems.length) {
    return otherProjectWorkItems.strayWorkItems.length - projectWorkItems.strayWorkItems.length;
  }
  return projectWorkItems.projectPath.localeCompare(otherProjectWorkItems.projectPath);
}
