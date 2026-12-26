// The ore patches: their size and their places on the strip left of the lines.
import type { OrePatch } from "../../api/generated/OrePatch";
import { ORE_COUNT_ROOT_PER_TILE, ORE_MAX_SIDE, ORE_MIN_SIDE, ORE_NAME_ROOM_HEIGHT, ORE_SIDE_BEFORE_GROWTH } from "./floorMeasures";
import type { Point, Rect } from "./geometry";

/** One ore patch on the strip left of the lines: the open work items on no line of one subgroup or project. */
export interface OreLayout {
  patch: OrePatch;
  /** A square whose side grows with the patch's count. */
  rect: Rect;
}

/** It grows with the square root of the count, so the area follows the count. */
function orePatchSide(workItemCount: number): number {
  const wantedSide: number = ORE_SIDE_BEFORE_GROWTH + Math.sqrt(workItemCount) / ORE_COUNT_ROOT_PER_TILE;
  return Math.min(ORE_MAX_SIDE, Math.max(ORE_MIN_SIDE, wantedSide));
}

/** The height the patches take one under the other, each with its name above it. */
export function orePatchesHeight(orePatches: OrePatch[]): number {
  return orePatches.reduce((height: number, orePatch: OrePatch): number => height + orePatchSide(orePatch.work_item_count) + ORE_NAME_ROOM_HEIGHT, 0);
}

/** The patches in their order, stacked on the strip left of the lines, whose top left corner is given. */
export function layOrePatches(orePatches: OrePatch[], stripTopLeftPoint: Point): OreLayout[] {
  const oreLayouts: OreLayout[] = [];
  let patchTop: number = stripTopLeftPoint.y + ORE_NAME_ROOM_HEIGHT;
  for (const orePatch of orePatches) {
    const sideLength: number = orePatchSide(orePatch.work_item_count);
    oreLayouts.push({ patch: orePatch, rect: { x: stripTopLeftPoint.x, y: patchTop, w: sideLength, h: sideLength } });
    patchTop += sideLength + ORE_NAME_ROOM_HEIGHT;
  }
  return oreLayouts;
}
