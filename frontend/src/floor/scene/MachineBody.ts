// The body of a station's machine: a steel housing whose silhouette and accent depend on the line (four shapes, chosen from the line's position),
// with an input port facing its belt on the left, an output port on the right, a header strip in the state's colour and a bay with one socket per place.
import type { Graphics } from "pixi.js";
import type { StationState } from "../../api/generated/StationState";
import type { Point } from "../layout/geometry";
import { MACHINE_HEADER_HEIGHT, SLOT_SIZE } from "../layout/floorMeasures";
import { machineColour, silhouetteAccent, stateColour, TILE } from "./floorPalette";
import { mixedColour } from "./mixedColour";

const SILHOUETTE_COUNT = 4;
/** The silhouettes, by what stands on the roof; the one left is the hopper's. The housing with a chimney is the chamfered one. */
const VENTS_SILHOUETTE_INDEX = 0;
const CHIMNEY_SILHOUETTE_INDEX = 1;
const TANK_SILHOUETTE_INDEX = 2;

const HIGHLIGHT_COLOUR = 0xffffff;
const SHADE_COLOUR = 0x000000;

// Every `TOP` is measured from the top of the housing: a negative one stands above it.

const VENT_POSITION_SHARES = [0.22, 0.44];
const VENT_TOP = -11;
const VENT_WIDTH = 20;
const VENT_HEIGHT = 14;
const VENT_CORNER_RADIUS = 2;
const VENT_FACE_INSET_WIDTH = 2;
const VENT_FACE_TOP = -9;
const VENT_FACE_WIDTH = 16;
const VENT_FACE_HEIGHT = 11;
const VENT_FACE_CORNER_RADIUS = 1.5;
const LOUVRE_COUNT = 3;
const LOUVRE_INSET_WIDTH = 4;
const FIRST_LOUVRE_TOP = -7;
const LOUVRE_PITCH = 3;
const LOUVRE_WIDTH = 12;
const LOUVRE_THICKNESS = 1.4;

const CHIMNEY_POSITION_SHARE = 0.3;
const CHIMNEY_TOP = -16;
const CHIMNEY_WIDTH = 16;
const CHIMNEY_HEIGHT = 20;
const CHIMNEY_FACE_INSET_WIDTH = 2;
const CHIMNEY_FACE_TOP = -14;
const CHIMNEY_FACE_WIDTH = 12;
const CHIMNEY_FACE_HEIGHT = 18;
const CHIMNEY_CAP_OVERHANG_WIDTH = 2;
const CHIMNEY_CAP_TOP = -18;
const CHIMNEY_CAP_WIDTH = 20;
const CHIMNEY_CAP_HEIGHT = 5;
const CHIMNEY_BAND_TOP = -8;
const CHIMNEY_BAND_THICKNESS = 2;

const TANK_POSITION_SHARE = 0.18;
const TANK_LENGTH_SHARE = 0.46;
const TANK_TOP = -13;
const TANK_HEIGHT = 18;
const TANK_CORNER_RADIUS = 9;
const TANK_FACE_INSET_WIDTH = 2;
const TANK_FACE_TOP = -11;
const TANK_FACE_HEIGHT = 14;
const TANK_FACE_CORNER_RADIUS = 7;
const TANK_HIGHLIGHT_INSET_WIDTH = 6;
const TANK_HIGHLIGHT_TOP = -9;
const TANK_HIGHLIGHT_THICKNESS = 3;
const TANK_HIGHLIGHT_CORNER_RADIUS = 1.5;
const TANK_HIGHLIGHT_OPACITY = 0.22;
const TANK_STRAP_POSITION_SHARES = [0.28, 0.5];
const TANK_STRAP_TOP = -12;
const TANK_STRAP_WIDTH = 3;
const TANK_STRAP_HEIGHT = 16;

const HOPPER_POSITION_SHARE = 0.2;
const HOPPER_WIDTH_SHARE = 0.42;
const HOPPER_RIGHT_SHARE = 0.62;
const HOPPER_TOP = -11;
const HOPPER_HEIGHT = 14;
const HOPPER_CORNER_RADIUS = 2;
const HOPPER_FACE_INSET_WIDTH = 2;
const HOPPER_FACE_TOP = -9;
const HOPPER_FACE_HEIGHT = 11;
const HOPPER_FACE_CORNER_RADIUS = 1.5;
/** The ribs stand between the sections. */
const HOPPER_SECTION_COUNT = 4;
const HOPPER_RIB_WIDTH = 2;
const MAST_OFFSET_FROM_HOPPER_RIGHT = 6;
const MAST_TOP = -17;
const MAST_WIDTH = 2;
const MAST_HEIGHT = 8;
const MAST_KNOB_OFFSET_FROM_HOPPER_RIGHT = 5;
const MAST_KNOB_RADIUS = 2;

const PORT_WIDTH = 6;
const PORT_HALF_HEIGHT = 14;
const PORT_FRAME_OVERHANG_WIDTH = 2;
const PORT_FRAME_WIDTH = 10;
/** Of the frame above and below the opening. */
const PORT_FRAME_THICKNESS = 3;
const PORT_TRIM_THICKNESS = 2;
const LEFT_PORT_X = -3;
const RIGHT_PORT_OFFSET_FROM_RIGHT = 5;

const SHADOW_OFFSET_X = 5;
const SHADOW_OFFSET_Y = 7;
const SHADOW_OPACITY = 0.45;

const BODY_FACE_INSET_WIDTH = 2.5;
const BODY_TINT_SHARE = 0.16;
const DIM_BODY_TINT_SHARE = 0.08;

const LIGHT_BAND_INSET_WIDTH = 8;
const LIT_BAND_TOP = 3;
const LIT_BAND_THICKNESS = 2;
const LIT_BAND_OPACITY = 0.1;
const DIM_LIT_BAND_OPACITY = 0.04;
const SHADED_BAND_OFFSET_FROM_BOTTOM = 6;
const SHADED_BAND_THICKNESS = 3;
const SHADED_BAND_OPACITY = 0.22;

const HEADER_STRIP_INSET_WIDTH = 6;
const HEADER_STRIP_TOP = 6;
const HEADER_STRIP_GAP_BELOW = 3;
const HEADER_STRIP_CORNER_RADIUS = 3;
const HEADER_STRIP_TINT_SHARE = 0.1;
const STATE_STRIPE_OFFSET_FROM_HEADER_BOTTOM = 4;
const STATE_STRIPE_THICKNESS = 3;
const DIM_STATE_STRIPE_OPACITY = 0.5;

const BAY_GAP_BELOW_HEADER = 3;
const BAY_OFFSET_FROM_BOTTOM = 8;
const SIDE_PANEL_INSET_WIDTH = 3;
const SIDE_PANEL_WIDTH = 3;
const SIDE_PANEL_OPACITY = 0.8;
const DIM_SIDE_PANEL_OPACITY = 0.3;
const BAY_INSET_WIDTH = 9;
const BAY_CORNER_RADIUS = 3;
const BAY_SHADE_THICKNESS = 2;
const BAY_SHADE_CORNER_RADIUS = 1;
const BAY_SHADE_OPACITY = 0.35;

const SLOT_CORNER_RADIUS = 3;
const SLOT_EDGE_THICKNESS = 1;
const SLOT_HIGHLIGHT_INSET_WIDTH = 2;
const SLOT_HIGHLIGHT_OFFSET_FROM_BOTTOM = 3;
const SLOT_HIGHLIGHT_THICKNESS = 1.2;
const SLOT_HIGHLIGHT_OPACITY = 0.07;

const BOLT_INSET_WIDTH = 9;
const BOLT_OFFSET_FROM_BOTTOM = 4.5;
const BOLT_RADIUS = 1.6;

/** The silhouette of the machines of the line at `lineIndex` in the configuration. */
export function silhouetteIndexOf(lineIndex: number): number {
  return ((lineIndex % SILHOUETTE_COUNT) + SILHOUETTE_COUNT) % SILHOUETTE_COUNT;
}

/** Corner cut of the housing per silhouette: square-ish, chamfered, rounded, square. */
const CORNER_RADIUS: readonly number[] = [5, 0, 12, 3];
const FALLBACK_CORNER_RADIUS = 4;
const CHAMFER_SIZE = 10;

function housing(
  g: Graphics,
  { left, top, width, height, silhouetteIndex }: { left: number; top: number; width: number; height: number; silhouetteIndex: number },
): Graphics {
  if (silhouetteIndex === CHIMNEY_SILHOUETTE_INDEX) {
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
  return g.roundRect(left, top, width, height, CORNER_RADIUS[silhouetteIndex] ?? FALLBACK_CORNER_RADIUS);
}

/** What sits on the roof, behind the housing: vents, a chimney, a tank or a raised block. */
function roof(
  g: Graphics,
  { width: bodyWidth, silhouetteIndex, accentColour, dim }: { width: number; silhouetteIndex: number; accentColour: number; dim: boolean },
): void {
  const bodyColour = dim ? machineColour.bodyDark : machineColour.body;
  switch (silhouetteIndex) {
    case VENTS_SILHOUETTE_INDEX:
      // Two louvred vents.
      for (const positionShare of VENT_POSITION_SHARES) {
        const x = bodyWidth * positionShare;
        g.roundRect(x, VENT_TOP, VENT_WIDTH, VENT_HEIGHT, VENT_CORNER_RADIUS).fill(machineColour.edge);
        g.roundRect(x + VENT_FACE_INSET_WIDTH, VENT_FACE_TOP, VENT_FACE_WIDTH, VENT_FACE_HEIGHT, VENT_FACE_CORNER_RADIUS).fill(accentColour);
        for (let louvreIndex = 0; louvreIndex < LOUVRE_COUNT; louvreIndex += 1) {
          g.rect(x + LOUVRE_INSET_WIDTH, FIRST_LOUVRE_TOP + louvreIndex * LOUVRE_PITCH, LOUVRE_WIDTH, LOUVRE_THICKNESS).fill(machineColour.edge);
        }
      }
      break;
    case CHIMNEY_SILHOUETTE_INDEX:
      // A chimney with a banded cap.
      g.rect(bodyWidth * CHIMNEY_POSITION_SHARE, CHIMNEY_TOP, CHIMNEY_WIDTH, CHIMNEY_HEIGHT).fill(machineColour.edge);
      g.rect(bodyWidth * CHIMNEY_POSITION_SHARE + CHIMNEY_FACE_INSET_WIDTH, CHIMNEY_FACE_TOP, CHIMNEY_FACE_WIDTH, CHIMNEY_FACE_HEIGHT).fill(bodyColour);
      g.rect(bodyWidth * CHIMNEY_POSITION_SHARE - CHIMNEY_CAP_OVERHANG_WIDTH, CHIMNEY_CAP_TOP, CHIMNEY_CAP_WIDTH, CHIMNEY_CAP_HEIGHT).fill(accentColour);
      g.rect(bodyWidth * CHIMNEY_POSITION_SHARE + CHIMNEY_FACE_INSET_WIDTH, CHIMNEY_BAND_TOP, CHIMNEY_FACE_WIDTH, CHIMNEY_BAND_THICKNESS).fill(accentColour);
      break;
    case TANK_SILHOUETTE_INDEX:
      // A tank lying on the roof, with straps.
      g.roundRect(bodyWidth * TANK_POSITION_SHARE, TANK_TOP, bodyWidth * TANK_LENGTH_SHARE, TANK_HEIGHT, TANK_CORNER_RADIUS).fill(machineColour.edge);
      g.roundRect(bodyWidth * TANK_POSITION_SHARE + TANK_FACE_INSET_WIDTH, TANK_FACE_TOP, bodyWidth * TANK_LENGTH_SHARE - 2 * TANK_FACE_INSET_WIDTH, TANK_FACE_HEIGHT, TANK_FACE_CORNER_RADIUS).fill(accentColour);
      g.roundRect(
        bodyWidth * TANK_POSITION_SHARE + TANK_HIGHLIGHT_INSET_WIDTH,
        TANK_HIGHLIGHT_TOP,
        bodyWidth * TANK_LENGTH_SHARE - 2 * TANK_HIGHLIGHT_INSET_WIDTH,
        TANK_HIGHLIGHT_THICKNESS,
        TANK_HIGHLIGHT_CORNER_RADIUS,
      ).fill({ color: HIGHLIGHT_COLOUR, alpha: TANK_HIGHLIGHT_OPACITY });
      for (const positionShare of TANK_STRAP_POSITION_SHARES) {
        g.rect(bodyWidth * positionShare, TANK_STRAP_TOP, TANK_STRAP_WIDTH, TANK_STRAP_HEIGHT).fill(machineColour.edge);
      }
      break;
    default:
      // A raised hopper block with a mast.
      g.roundRect(bodyWidth * HOPPER_POSITION_SHARE, HOPPER_TOP, bodyWidth * HOPPER_WIDTH_SHARE, HOPPER_HEIGHT, HOPPER_CORNER_RADIUS).fill(machineColour.edge);
      g.roundRect(bodyWidth * HOPPER_POSITION_SHARE + HOPPER_FACE_INSET_WIDTH, HOPPER_FACE_TOP, bodyWidth * HOPPER_WIDTH_SHARE - 2 * HOPPER_FACE_INSET_WIDTH, HOPPER_FACE_HEIGHT, HOPPER_FACE_CORNER_RADIUS).fill(accentColour);
      for (let ribIndex = 1; ribIndex < HOPPER_SECTION_COUNT; ribIndex += 1) {
        g.rect(
          bodyWidth * HOPPER_POSITION_SHARE + (bodyWidth * HOPPER_WIDTH_SHARE * ribIndex) / HOPPER_SECTION_COUNT - HOPPER_RIB_WIDTH / 2,
          HOPPER_FACE_TOP,
          HOPPER_RIB_WIDTH,
          HOPPER_FACE_HEIGHT,
        ).fill(machineColour.edge);
      }
      g.rect(bodyWidth * HOPPER_RIGHT_SHARE - MAST_OFFSET_FROM_HOPPER_RIGHT, MAST_TOP, MAST_WIDTH, MAST_HEIGHT).fill(machineColour.edge);
      g.circle(bodyWidth * HOPPER_RIGHT_SHARE - MAST_KNOB_OFFSET_FROM_HOPPER_RIGHT, MAST_TOP, MAST_KNOB_RADIUS).fill(accentColour);
      break;
  }
}

/** A port: an opening in the wall at the height of the belt, framed in steel. */
function port(g: Graphics, { left, centreY, accentColour }: { left: number; centreY: number; accentColour: number }): void {
  g.rect(left - PORT_FRAME_OVERHANG_WIDTH, centreY - PORT_HALF_HEIGHT - PORT_FRAME_THICKNESS, PORT_FRAME_WIDTH, 2 * PORT_HALF_HEIGHT + 2 * PORT_FRAME_THICKNESS).fill(machineColour.edge);
  g.rect(left, centreY - PORT_HALF_HEIGHT, PORT_WIDTH, 2 * PORT_HALF_HEIGHT).fill(machineColour.port);
  g.rect(left - PORT_FRAME_OVERHANG_WIDTH, centreY - PORT_HALF_HEIGHT - PORT_FRAME_THICKNESS, PORT_FRAME_WIDTH, PORT_TRIM_THICKNESS).fill(accentColour);
  g.rect(left - PORT_FRAME_OVERHANG_WIDTH, centreY + PORT_HALF_HEIGHT + (PORT_FRAME_THICKNESS - PORT_TRIM_THICKNESS), PORT_FRAME_WIDTH, PORT_TRIM_THICKNESS).fill(accentColour);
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
  housing(g, { left: SHADOW_OFFSET_X, top: SHADOW_OFFSET_Y, width, height, silhouetteIndex }).fill({ color: machineColour.shadow, alpha: SHADOW_OPACITY });
  roof(g, { width, silhouetteIndex, accentColour: dim ? machineColour.bodyDark : accentColour, dim });
  housing(g, { left: 0, top: 0, width, height, silhouetteIndex }).fill(machineColour.edge);
  // The housing takes a tint of the line's accent, so a line's machines read as one family.
  housing(g, {
    left: BODY_FACE_INSET_WIDTH,
    top: BODY_FACE_INSET_WIDTH,
    width: width - 2 * BODY_FACE_INSET_WIDTH,
    height: height - 2 * BODY_FACE_INSET_WIDTH,
    silhouetteIndex,
  }).fill(mixedColour(dim ? machineColour.bodyDark : machineColour.body, { towards: accentColour, share: dim ? DIM_BODY_TINT_SHARE : BODY_TINT_SHARE }));
  // Light from the top-left: a lit band along the top, a shaded band along the bottom.
  g.rect(LIGHT_BAND_INSET_WIDTH, LIT_BAND_TOP, width - 2 * LIGHT_BAND_INSET_WIDTH, LIT_BAND_THICKNESS).fill({ color: HIGHLIGHT_COLOUR, alpha: dim ? DIM_LIT_BAND_OPACITY : LIT_BAND_OPACITY });
  g.rect(LIGHT_BAND_INSET_WIDTH, height - SHADED_BAND_OFFSET_FROM_BOTTOM, width - 2 * LIGHT_BAND_INSET_WIDTH, SHADED_BAND_THICKNESS).fill({ color: SHADE_COLOUR, alpha: SHADED_BAND_OPACITY });

  // Header strip, with the state's colour along its lower edge.
  g.roundRect(
    HEADER_STRIP_INSET_WIDTH,
    HEADER_STRIP_TOP,
    width - 2 * HEADER_STRIP_INSET_WIDTH,
    headerHeight - HEADER_STRIP_TOP - HEADER_STRIP_GAP_BELOW,
    HEADER_STRIP_CORNER_RADIUS,
  ).fill(dim ? machineColour.bay : mixedColour(machineColour.plate, { towards: accentColour, share: HEADER_STRIP_TINT_SHARE }));
  g.rect(HEADER_STRIP_INSET_WIDTH, headerHeight - STATE_STRIPE_OFFSET_FROM_HEADER_BOTTOM, width - 2 * HEADER_STRIP_INSET_WIDTH, STATE_STRIPE_THICKNESS).fill({ color: stateColour[stationState], alpha: dim ? DIM_STATE_STRIPE_OPACITY : 1 });

  // Side panels in the line's accent, then the bay.
  const bayTop = headerHeight + BAY_GAP_BELOW_HEADER;
  const bayBottom = height - BAY_OFFSET_FROM_BOTTOM;
  g.rect(SIDE_PANEL_INSET_WIDTH, bayTop, SIDE_PANEL_WIDTH, bayBottom - bayTop).fill({ color: accentColour, alpha: dim ? DIM_SIDE_PANEL_OPACITY : SIDE_PANEL_OPACITY });
  g.rect(width - (SIDE_PANEL_INSET_WIDTH + SIDE_PANEL_WIDTH), bayTop, SIDE_PANEL_WIDTH, bayBottom - bayTop).fill({ color: accentColour, alpha: dim ? DIM_SIDE_PANEL_OPACITY : SIDE_PANEL_OPACITY });
  g.roundRect(BAY_INSET_WIDTH, bayTop, width - 2 * BAY_INSET_WIDTH, bayBottom - bayTop, BAY_CORNER_RADIUS).fill(machineColour.bay);
  g.roundRect(BAY_INSET_WIDTH, bayTop, width - 2 * BAY_INSET_WIDTH, BAY_SHADE_THICKNESS, BAY_SHADE_CORNER_RADIUS).fill({ color: SHADE_COLOUR, alpha: BAY_SHADE_OPACITY });
  const slotSize = SLOT_SIZE * TILE;
  for (const slotPoint of slotPoints) {
    g.roundRect(slotPoint.x - slotSize / 2, slotPoint.y - slotSize / 2, slotSize, slotSize, SLOT_CORNER_RADIUS).fill(machineColour.slot).stroke({ width: SLOT_EDGE_THICKNESS, color: machineColour.slotEdge });
    g.rect(
      slotPoint.x - slotSize / 2 + SLOT_HIGHLIGHT_INSET_WIDTH,
      slotPoint.y + slotSize / 2 - SLOT_HIGHLIGHT_OFFSET_FROM_BOTTOM,
      slotSize - 2 * SLOT_HIGHLIGHT_INSET_WIDTH,
      SLOT_HIGHLIGHT_THICKNESS,
    ).fill({ color: HIGHLIGHT_COLOUR, alpha: SLOT_HIGHLIGHT_OPACITY });
  }

  // Ports at the belt's height (the middle of the body).
  port(g, { left: LEFT_PORT_X, centreY: height / 2, accentColour: dim ? machineColour.slotEdge : accentColour });
  port(g, { left: width - RIGHT_PORT_OFFSET_FROM_RIGHT, centreY: height / 2, accentColour: dim ? machineColour.slotEdge : accentColour });

  for (const [x, y] of [
    [BOLT_INSET_WIDTH, height - BOLT_OFFSET_FROM_BOTTOM],
    [width - BOLT_INSET_WIDTH, height - BOLT_OFFSET_FROM_BOTTOM],
  ] as const) {
    g.circle(x, y, BOLT_RADIUS).fill(machineColour.bolt);
  }
}
