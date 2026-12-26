// The feed graph as trees: each line that ends is a root, the lines feeding it are its feeders.
import type { LineWithFloor } from "./lineWithFloor";

/** A line and the lines feeding it, each with its own feeders. */
export interface LineNode {
  lineWithFloor: LineWithFloor;
  /** In the order of the configuration. */
  feederLineNodes: LineNode[];
}

/** One tree per line that ends, in the order of the configuration; the lines feeding a line are its feeders, recursively. */
export function lineTree(allLinesWithFloor: LineWithFloor[]): LineNode[] {
  return allLinesWithFloor.filter(({ line }) => line.destination.kind === "ends_at").map((lineWithFloor) => lineNodeOf(lineWithFloor, allLinesWithFloor));
}

function lineNodeOf(lineWithFloor: LineWithFloor, allLinesWithFloor: LineWithFloor[]): LineNode {
  const feederLinesWithFloor: LineWithFloor[] = allLinesWithFloor.filter(({ line }) => line.destination.kind === "feeds" && line.destination.line === lineWithFloor.line.key);
  return { lineWithFloor, feederLineNodes: feederLinesWithFloor.map((feeder) => lineNodeOf(feeder, allLinesWithFloor)) };
}
