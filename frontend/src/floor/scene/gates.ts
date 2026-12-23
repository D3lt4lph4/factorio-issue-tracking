// Where the walls of the factories are opened for the railway. The walls and the trains both read this list, so a gate and
// its opening always have the same place in it.
import type { FactoryLayout, FloorLayout } from "../layout/floorLayout";

export interface GateSpot {
  factory: FactoryLayout;
  wall: "west" | "east";
  /** The centre of the gate, in tiles from the top. */
  y: number;
  /** What the trains pass to open it: the track along the top or the bottom crossing the wall, or the depot outside it. */
  by: "top" | "bottom" | "depot";
}

/** Factory by factory: the main one has a gate towards the depot; a column factory has one in its left wall then one in its right wall. */
export function gateSpots(layout: FloorLayout): GateSpot[] {
  return layout.factories.flatMap((factory): GateSpot[] => {
    if (factory.kind === "main") {
      const depot = layout.depot?.rect;
      return depot ? [{ factory, wall: "east", y: depot.y + depot.h / 2, by: "depot" }] : [];
    }
    const by = factory.kind === "up" ? "top" : "bottom";
    const rail = layout.rails.find((each) => each.side === by);
    if (!rail) {
      return [];
    }
    const y = rail.rect.y + rail.rect.h / 2;
    return [
      { factory, wall: "west", y, by },
      { factory, wall: "east", y, by },
    ];
  });
}
