// The body of a station's machine: a steel housing whose silhouette and accent depend on the line (four shapes, chosen from the line's position),
// with an input port facing its belt on the left, an output port on the right, a header strip in the state's colour and a bay with one socket per place.
import type { Graphics } from "pixi.js";
import type { StationState } from "../../api/generated/StationState";
import type { Point } from "../layout/geometry";
import { MACHINE_HEADER_HEIGHT, SLOT_SIZE } from "../layout/floorMeasures";
import { machineColour, silhouetteAccent, stateColour, TILE } from "./floorPalette";
import { mixedColour } from "./mixedColour";

const SILHOUETTE_COUNT = 4;

/** The silhouette of the machines of the line at `lineIndex` in the configuration. */
export function silhouetteIndexOf(lineIndex: number): number {
  return ((lineIndex % SILHOUETTE_COUNT) + SILHOUETTE_COUNT) % SILHOUETTE_COUNT;
}

/** Corner cut of the housing per silhouette: square-ish, chamfered, rounded, square. */
const CORNER_RADIUS: readonly number[] = [5, 0, 12, 3];
const CHAMFER_SIZE = 10;

function housing(
  g: Graphics,
  { left, top, width, height, silhouetteIndex }: { left: number; top: number; width: number; height: number; silhouetteIndex: number },
): Graphics {
  if (silhouetteIndex === 1) {
    return g.poly([
      left + CHAMFER_SIZE, top,
      left + width - CHAMFER_SIZE, top,
      left + width, top + CHAMFER_SIZE,
      left + width, top + height - CHAMFER_SIZE,
      left + width - CHAMFER_SIZE, top + height,
      left + CHAMFER_SIZE, top + height,
      left, top + height - CHAMFER_SIZE,
      left, top + CHAMFER_SIZE,
    ]);
  }
  return g.roundRect(left, top, width, height, CORNER_RADIUS[silhouetteIndex] ?? 4);
}

/** What sits on the roof, behind the housing: vents, a chimney, a tank or a raised block. */
function roof(
  g: Graphics,
  { width: bodyWidth, silhouetteIndex, accentColour, dim }: { width: number; silhouetteIndex: number; accentColour: number; dim: boolean },
): void {
  const bodyColour = dim ? machineColour.bodyDark : machineColour.body;
  switch (silhouetteIndex) {
    case 0:
      // Two louvred vents.
      for (const x of [bodyWidth * 0.22, bodyWidth * 0.44]) {
        g.roundRect(x, -11, 20, 14, 2).fill(machineColour.edge);
        g.roundRect(x + 2, -9, 16, 11, 1.5).fill(accentColour);
        for (let louvreIndex = 0; louvreIndex < 3; louvreIndex += 1) {
          g.rect(x + 4, -7 + louvreIndex * 3, 12, 1.4).fill(machineColour.edge);
        }
      }
      break;
    case 1:
      // A chimney with a banded cap.
      g.rect(bodyWidth * 0.3, -16, 16, 20).fill(machineColour.edge);
      g.rect(bodyWidth * 0.3 + 2, -14, 12, 18).fill(bodyColour);
      g.rect(bodyWidth * 0.3 - 2, -18, 20, 5).fill(accentColour);
      g.rect(bodyWidth * 0.3 + 2, -8, 12, 2).fill(accentColour);
      break;
    case 2:
      // A tank lying on the roof, with straps.
      g.roundRect(bodyWidth * 0.18, -13, bodyWidth * 0.46, 18, 9).fill(machineColour.edge);
      g.roundRect(bodyWidth * 0.18 + 2, -11, bodyWidth * 0.46 - 4, 14, 7).fill(accentColour);
      g.roundRect(bodyWidth * 0.18 + 6, -9, bodyWidth * 0.46 - 12, 3, 1.5).fill({ color: 0xffffff, alpha: 0.22 });
      for (const x of [bodyWidth * 0.28, bodyWidth * 0.5]) {
        g.rect(x, -12, 3, 16).fill(machineColour.edge);
      }
      break;
    default:
      // A raised hopper block with a mast.
      g.roundRect(bodyWidth * 0.2, -11, bodyWidth * 0.42, 14, 2).fill(machineColour.edge);
      g.roundRect(bodyWidth * 0.2 + 2, -9, bodyWidth * 0.42 - 4, 11, 1.5).fill(accentColour);
      for (let ribIndex = 1; ribIndex < 4; ribIndex += 1) {
        g.rect(bodyWidth * 0.2 + (bodyWidth * 0.42 * ribIndex) / 4 - 1, -9, 2, 11).fill(machineColour.edge);
      }
      g.rect(bodyWidth * 0.62 - 6, -17, 2, 8).fill(machineColour.edge);
      g.circle(bodyWidth * 0.62 - 5, -17, 2).fill(accentColour);
      break;
  }
}

/** A port: an opening in the wall at the height of the belt, framed in steel. */
function port(g: Graphics, { left, centreY, accentColour }: { left: number; centreY: number; accentColour: number }): void {
  const halfHeight = 14;
  g.rect(left - 2, centreY - halfHeight - 3, 10, 2 * halfHeight + 6).fill(machineColour.edge);
  g.rect(left, centreY - halfHeight, 6, 2 * halfHeight).fill(machineColour.port);
  g.rect(left - 2, centreY - halfHeight - 3, 10, 2).fill(accentColour);
  g.rect(left - 2, centreY + halfHeight + 1, 10, 2).fill(accentColour);
}

/**
 * Draws into `g` (cleared first), in the machine's own pixels: (0, 0) is the top-left of a body of `width` × `height`.
 * `slotPoints` are the places' centres in the same pixels.
 */
export function drawMachineBody(
  g: Graphics,
  { width, height, silhouetteIndex, stationState, slotPoints }: { width: number; height: number; silhouetteIndex: number; stationState: StationState; slotPoints: readonly Point[] },
): void {
  const dim = stationState === "starved";
  const accentColour = silhouetteAccent[silhouetteIndex] ?? silhouetteAccent[0]!;
  const headerHeight = MACHINE_HEADER_HEIGHT * TILE;
  g.clear();
  housing(g, { left: 5, top: 7, width, height, silhouetteIndex }).fill({ color: machineColour.shadow, alpha: 0.45 });
  roof(g, { width, silhouetteIndex, accentColour: dim ? machineColour.bodyDark : accentColour, dim });
  housing(g, { left: 0, top: 0, width, height, silhouetteIndex }).fill(machineColour.edge);
  // The housing takes a tint of the line's accent, so a line's machines read as one family.
  housing(g, { left: 2.5, top: 2.5, width: width - 5, height: height - 5, silhouetteIndex }).fill(mixedColour(dim ? machineColour.bodyDark : machineColour.body, { towards: accentColour, share: dim ? 0.08 : 0.16 }));
  // Light from the top-left: a lit band along the top, a shaded band along the bottom.
  g.rect(8, 3, width - 16, 2).fill({ color: 0xffffff, alpha: dim ? 0.04 : 0.1 });
  g.rect(8, height - 6, width - 16, 3).fill({ color: 0x000000, alpha: 0.22 });

  // Header strip, with the state's colour along its lower edge.
  g.roundRect(6, 6, width - 12, headerHeight - 9, 3).fill(dim ? machineColour.bay : mixedColour(machineColour.plate, { towards: accentColour, share: 0.1 }));
  g.rect(6, headerHeight - 4, width - 12, 3).fill({ color: stateColour[stationState], alpha: dim ? 0.5 : 1 });

  // Side panels in the line's accent, then the bay.
  const bayTop = headerHeight + 3;
  const bayBottom = height - 8;
  g.rect(3, bayTop, 3, bayBottom - bayTop).fill({ color: accentColour, alpha: dim ? 0.3 : 0.8 });
  g.rect(width - 6, bayTop, 3, bayBottom - bayTop).fill({ color: accentColour, alpha: dim ? 0.3 : 0.8 });
  g.roundRect(9, bayTop, width - 18, bayBottom - bayTop, 3).fill(machineColour.bay);
  g.roundRect(9, bayTop, width - 18, 2, 1).fill({ color: 0x000000, alpha: 0.35 });
  const slotSize = SLOT_SIZE * TILE;
  for (const slotPoint of slotPoints) {
    g.roundRect(slotPoint.x - slotSize / 2, slotPoint.y - slotSize / 2, slotSize, slotSize, 3).fill(machineColour.slot).stroke({ width: 1, color: machineColour.slotEdge });
    g.rect(slotPoint.x - slotSize / 2 + 2, slotPoint.y + slotSize / 2 - 3, slotSize - 4, 1.2).fill({ color: 0xffffff, alpha: 0.07 });
  }

  // Ports at the belt's height (the middle of the body).
  port(g, { left: -3, centreY: height / 2, accentColour: dim ? machineColour.slotEdge : accentColour });
  port(g, { left: width - 5, centreY: height / 2, accentColour: dim ? machineColour.slotEdge : accentColour });

  for (const [x, y] of [
    [9, height - 4.5],
    [width - 9, height - 4.5],
  ] as const) {
    g.circle(x, y, 1.6).fill(machineColour.bolt);
  }
}
