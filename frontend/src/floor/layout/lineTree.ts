// The feed graph as trees: each line that does not feed another (or feeds an unknown line) is a root, the lines feeding it are its feeders.
import type { Factory } from "../../api/generated/Factory";
import type { Line } from "../../api/generated/Line";

export interface LineNode {
  line: Line;
  /** In the order of the configuration. */
  feeders: LineNode[];
}

/** Roots in the order of the configuration. A line caught in a cycle (the configuration forbids it) becomes a root rather than vanishing. */
export function lineTree(factory: Factory): LineNode[] {
  const keys = new Set(factory.lines.map((line) => line.key));
  const fedLine = (line: Line): string | null =>
    line.destination.kind === "feeds" && keys.has(line.destination.line) ? line.destination.line : null;

  const placed = new Set<string>();
  const build = (line: Line): LineNode => {
    placed.add(line.key);
    const feeders = factory.lines
      .filter((other) => fedLine(other) === line.key && !placed.has(other.key))
      .map(build);
    return { line, feeders };
  };

  const roots = factory.lines.filter((line) => fedLine(line) === null).map(build);
  for (const line of factory.lines) {
    if (!placed.has(line.key)) {
      roots.push(build(line));
    }
  }
  return roots;
}
