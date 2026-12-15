// The items of an ore patch as its panel lists them: under the project each comes from.
// Pure TypeScript: no Vue, no drawing.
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
    const held = byProject.get(item.project_path);
    if (held) {
      held.push(item);
    } else {
      byProject.set(item.project_path, [item]);
    }
  }
  return [...byProject]
    .map(([project, held]) => ({ project, items: held }))
    .sort((a, b) => b.items.length - a.items.length || a.project.localeCompare(b.project));
}
