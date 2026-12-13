// The body of a station's machine: a steel housing whose silhouette and accent depend on the line (four shapes, chosen from the line's position),
// with an input port facing its belt on the left, an output port on the right, a header strip in the state's colour and a bay with one socket per place.
import type { Graphics } from "pixi.js";
import type { StationState } from "../../api/generated/StationState";
import type { Point } from "../layout/geometry";
import { MACHINE_HEADER, SLOT_SIZE } from "../layout/floorMeasures";
import { machineColour, silhouetteAccent, stateColour, TILE } from "./floorPalette";

export const SILHOUETTES = 4;

/** The silhouette of the machines of the line at `lineIndex` in the configuration. */
export function silhouetteOf(lineIndex: number): number {
  return ((lineIndex % SILHOUETTES) + SILHOUETTES) % SILHOUETTES;
}

function mix(a: number, b: number, t: number): number {
  const channel = (shift: number) => Math.round(((a >> shift) & 255) * (1 - t) + ((b >> shift) & 255) * t);
  return (channel(16) << 16) | (channel(8) << 8) | channel(0);
}

/** Corner cut of the housing per silhouette: square-ish, chamfered, rounded, square. */
const CORNER: readonly number[] = [5, 0, 12, 3];
const CHAMFER = 10;

function housing(g: Graphics, x: number, y: number, w: number, h: number, silhouette: number): Graphics {
  if (silhouette === 1) {
    return g.poly([
      x + CHAMFER, y,
      x + w - CHAMFER, y,
      x + w, y + CHAMFER,
      x + w, y + h - CHAMFER,
      x + w - CHAMFER, y + h,
      x + CHAMFER, y + h,
      x, y + h - CHAMFER,
      x, y + CHAMFER,
    ]);
  }
  return g.roundRect(x, y, w, h, CORNER[silhouette] ?? 4);
}

/** What sits on the roof, behind the housing: vents, a chimney, a tank or a raised block. */
function roof(g: Graphics, w: number, silhouette: number, accent: number, dim: boolean): void {
  const body = dim ? machineColour.bodyDark : machineColour.body;
  switch (silhouette) {
    case 0:
      // Two louvred vents.
      for (const x of [w * 0.22, w * 0.44]) {
        g.roundRect(x, -11, 20, 14, 2).fill(machineColour.edge);
        g.roundRect(x + 2, -9, 16, 11, 1.5).fill(accent);
        for (let line = 0; line < 3; line += 1) {
          g.rect(x + 4, -7 + line * 3, 12, 1.4).fill(machineColour.edge);
        }
      }
      break;
    case 1:
      // A chimney with a banded cap.
      g.rect(w * 0.3, -16, 16, 20).fill(machineColour.edge);
      g.rect(w * 0.3 + 2, -14, 12, 18).fill(body);
      g.rect(w * 0.3 - 2, -18, 20, 5).fill(accent);
      g.rect(w * 0.3 + 2, -8, 12, 2).fill(accent);
      break;
    case 2:
      // A tank lying on the roof, with straps.
      g.roundRect(w * 0.18, -13, w * 0.46, 18, 9).fill(machineColour.edge);
      g.roundRect(w * 0.18 + 2, -11, w * 0.46 - 4, 14, 7).fill(accent);
      g.roundRect(w * 0.18 + 6, -9, w * 0.46 - 12, 3, 1.5).fill({ color: 0xffffff, alpha: 0.22 });
      for (const x of [w * 0.28, w * 0.5]) {
        g.rect(x, -12, 3, 16).fill(machineColour.edge);
      }
      break;
    default:
      // A raised hopper block with a mast.
      g.roundRect(w * 0.2, -11, w * 0.42, 14, 2).fill(machineColour.edge);
      g.roundRect(w * 0.2 + 2, -9, w * 0.42 - 4, 11, 1.5).fill(accent);
      for (let rib = 1; rib < 4; rib += 1) {
        g.rect(w * 0.2 + (w * 0.42 * rib) / 4 - 1, -9, 2, 11).fill(machineColour.edge);
      }
      g.rect(w * 0.62 - 6, -17, 2, 8).fill(machineColour.edge);
      g.circle(w * 0.62 - 5, -17, 2).fill(accent);
      break;
  }
}

/** A port: an opening in the wall at the height of the belt, framed in steel. */
function port(g: Graphics, x: number, centreY: number, accent: number): void {
  const half = 14;
  g.rect(x - 2, centreY - half - 3, 10, 2 * half + 6).fill(machineColour.edge);
  g.rect(x, centreY - half, 6, 2 * half).fill(machineColour.port);
  g.rect(x - 2, centreY - half - 3, 10, 2).fill(accent);
  g.rect(x - 2, centreY + half + 1, 10, 2).fill(accent);
}

/**
 * Draws into `g` (cleared first), in the machine's own pixels: (0, 0) is the top-left of a body of `width` × `height`.
 * `slots` are the places' centres in the same pixels.
 */
export function drawMachineBody(
  g: Graphics,
  width: number,
  height: number,
  silhouette: number,
  state: StationState,
  slots: readonly Point[],
): void {
  const dim = state === "starved";
  const accent = silhouetteAccent[silhouette] ?? silhouetteAccent[0]!;
  const header = MACHINE_HEADER * TILE;
  g.clear();
  housing(g, 5, 7, width, height, silhouette).fill({ color: machineColour.shadow, alpha: 0.45 });
  roof(g, width, silhouette, dim ? machineColour.bodyDark : accent, dim);
  housing(g, 0, 0, width, height, silhouette).fill(machineColour.edge);
  // The housing takes a tint of the line's accent, so a line's machines read as one family.
  housing(g, 2.5, 2.5, width - 5, height - 5, silhouette).fill(mix(dim ? machineColour.bodyDark : machineColour.body, accent, dim ? 0.08 : 0.16));
  // Light from the top-left: a lit band along the top, a shaded band along the bottom.
  g.rect(8, 3, width - 16, 2).fill({ color: 0xffffff, alpha: dim ? 0.04 : 0.1 });
  g.rect(8, height - 6, width - 16, 3).fill({ color: 0x000000, alpha: 0.22 });

  // Header strip, with the state's colour along its lower edge.
  g.roundRect(6, 6, width - 12, header - 9, 3).fill(dim ? machineColour.bay : mix(machineColour.plate, accent, 0.1));
  g.rect(6, header - 4, width - 12, 3).fill({ color: stateColour[state], alpha: dim ? 0.5 : 1 });

  // Side panels in the line's accent, then the bay.
  const bayTop = header + 3;
  const bayBottom = height - 8;
  g.rect(3, bayTop, 3, bayBottom - bayTop).fill({ color: accent, alpha: dim ? 0.3 : 0.8 });
  g.rect(width - 6, bayTop, 3, bayBottom - bayTop).fill({ color: accent, alpha: dim ? 0.3 : 0.8 });
  g.roundRect(9, bayTop, width - 18, bayBottom - bayTop, 3).fill(machineColour.bay);
  g.roundRect(9, bayTop, width - 18, 2, 1).fill({ color: 0x000000, alpha: 0.35 });
  const size = SLOT_SIZE * TILE;
  for (const slot of slots) {
    g.roundRect(slot.x - size / 2, slot.y - size / 2, size, size, 3).fill(machineColour.slot).stroke({ width: 1, color: machineColour.slotEdge });
    g.rect(slot.x - size / 2 + 2, slot.y + size / 2 - 3, size - 4, 1.2).fill({ color: 0xffffff, alpha: 0.07 });
  }

  // Ports at the belt's height (the middle of the body).
  port(g, -3, height / 2, dim ? machineColour.slotEdge : accent);
  port(g, width - 5, height / 2, dim ? machineColour.slotEdge : accent);

  for (const [x, y] of [
    [9, height - 4.5],
    [width - 9, height - 4.5],
  ] as const) {
    g.circle(x, y, 1.6).fill(machineColour.bolt);
  }
}
