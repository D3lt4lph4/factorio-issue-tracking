// The feed graph as trees: each line that ends is a root, the lines feeding it are its feeders.
import type { LineWithFloor } from "./lineWithFloor";

/** A line and the lines feeding it, each with its own feeders. */
export interface LineNode {
  lineWithFloor: LineWithFloor;
  /** In the order of the configuration. */
  feeders: LineNode[];
}

/** One tree per line that ends, in the order of the configuration; the lines feeding a line are its feeders, recursively. */
export function lineTree(allLines: LineWithFloor[]): LineNode[] {
  return allLines.filter(({ line }) => line.destination.kind === "ends_at").map((lineWithFloor) => lineNodeOf(lineWithFloor, allLines));
}

function lineNodeOf(lineWithFloor: LineWithFloor, allLines: LineWithFloor[]): LineNode {
  const feeders = allLines.filter(({ line }) => line.destination.kind === "feeds" && line.destination.line === lineWithFloor.line.key);
  return { lineWithFloor, feeders: feeders.map((feeder) => lineNodeOf(feeder, allLines)) };
}
