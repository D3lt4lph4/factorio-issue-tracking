// The colours and the tile size of the drawn floor. The legend and the station panel read the item colours from here too.
import type { AgeTone } from "../../api/generated/AgeTone";
import type { StationState } from "../../api/generated/StationState";

/** Pixels per tile in world space, before the camera's zoom. */
export const TILE = 40;

export const FONT_FAMILY = "system-ui, -apple-system, 'Segoe UI', Roboto, sans-serif";

export const floorColour = {
  ground: 0x16191d,
  tile: 0x1c2025,
  tileAlternate: 0x1a1e22,
  seam: 0x111316,
  bolt: 0x272c33,
};

export const beltColour = {
  moving: { base: 0x2a2f36, slat: 0x23272d, chevron: 0x4d5664, rail: 0x5d6673, roller: 0x3a414b },
  stopped: { base: 0x3b231f, slat: 0x311d1a, chevron: 0x63372e, rail: 0x86503f, roller: 0x4a2a24 },
};

export const machineColour = {
  shadow: 0x000000,
  edge: 0x1f242b,
  body: 0x363e4a,
  plate: 0x414b59,
  bay: 0x22272e,
  slot: 0x2c323b,
  slotEdge: 0x56616f,
};

export const stateColour: Record<StationState, number> = {
  running: 0x4cc985,
  bottleneck: 0xff5b47,
  blocked: 0xf2b134,
  starved: 0x8a93a0,
};

/** Differ in lightness as well as hue: light blue, mid amber, dark red. */
export const toneColour: Record<AgeTone, number> = {
  within: 0x93cff2,
  up_to_twice: 0xd88a1c,
  beyond: 0x9c2a1e,
};

export const itemColour = {
  edge: 0xf1f3f6,
  warning: 0xffd640,
  warningEdge: 0x1a1a1a,
};

export const chestColour = {
  body: 0x3f4652,
  strap: 0x2a2f37,
  rivet: 0x8a93a0,
  releasedTrim: 0xc9a54a,
  releasedBody: 0x3b3a33,
};

export const selectionColour = 0x5ee3ff;

export const textColour = {
  strong: 0xeef1f5,
  muted: 0xa3acb8,
  warning: 0xffb35c,
};

/** For CSS: `#rrggbb`. */
export function cssColour(colour: number): string {
  return `#${colour.toString(16).padStart(6, "0")}`;
}
