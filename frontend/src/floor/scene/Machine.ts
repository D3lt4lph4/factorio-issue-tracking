// A station drawn as a machine: a steel body with a status light and state word, a bay with one slot per place, the step name above and, when items lack a requirement, how many below.
// Each state differs in colour and in form: the light's shape, the body's edge (thick for bottleneck and blocked, dashed for starved).
import { Container, Graphics } from "pixi.js";
import type { StationState } from "../../api/generated/StationState";
import { lackingWords } from "../../station/stationExplanation";
import { MACHINE_HEADER, SLOT_SIZE } from "../layout/floorMeasures";
import type { StationLayout } from "../layout/floorLayout";
import { floorText } from "./floorText";
import { machineColour, selectionColour, stateColour, textColour, TILE } from "./floorPalette";

const STATE_WORD: Record<StationState, string> = {
  running: "RUNNING",
  bottleneck: "BOTTLENECK",
  blocked: "BLOCKED",
  starved: "STARVED",
};

function dashedRect(graphics: Graphics, width: number, height: number, colour: number): void {
  const dash = 7;
  const gap = 5;
  const side = (fromX: number, fromY: number, toX: number, toY: number) => {
    const length = Math.hypot(toX - fromX, toY - fromY);
    for (let at = 0; at < length; at += dash + gap) {
      const end = Math.min(at + dash, length);
      graphics
        .moveTo(fromX + ((toX - fromX) * at) / length, fromY + ((toY - fromY) * at) / length)
        .lineTo(fromX + ((toX - fromX) * end) / length, fromY + ((toY - fromY) * end) / length);
    }
  };
  side(0, 0, width, 0);
  side(width, 0, width, height);
  side(width, height, 0, height);
  side(0, height, 0, 0);
  graphics.stroke({ width: 2, color: colour });
}

/** Running: a round light; bottleneck: a warning triangle; blocked: a square; starved: an unlit ring. */
function statusLight(state: StationState, x: number, y: number): Graphics {
  const colour = stateColour[state];
  const light = new Graphics();
  const radius = 7;
  if (state !== "starved") {
    light.circle(x, y, radius + 5).fill({ color: colour, alpha: 0.22 });
  }
  switch (state) {
    case "running":
      light.circle(x, y, radius).fill(colour).stroke({ width: 1.5, color: 0x0d0f12 });
      break;
    case "bottleneck":
      light
        .poly([x, y - radius - 1, x + radius + 1, y + radius - 1, x - radius - 1, y + radius - 1])
        .fill(colour)
        .stroke({ width: 1.5, color: 0x0d0f12 });
      light.rect(x - 1, y - 3, 2, 5).fill(0x0d0f12);
      light.rect(x - 1, y + 3, 2, 2).fill(0x0d0f12);
      break;
    case "blocked":
      light
        .rect(x - radius + 1, y - radius + 1, 2 * radius - 2, 2 * radius - 2)
        .fill(colour)
        .stroke({ width: 1.5, color: 0x0d0f12 });
      light.rect(x - radius + 3, y - 1.5, 2 * radius - 6, 3).fill(0x0d0f12);
      break;
    case "starved":
      light.circle(x, y, radius).fill(0x1a1d22).stroke({ width: 2, color: colour });
      break;
  }
  return light;
}

export class Machine extends Container {
  private readonly outline: Graphics;

  constructor(readonly layout: StationLayout) {
    super();
    const { rect, station, step, slots } = layout;
    const width = rect.w * TILE;
    const height = rect.h * TILE;
    const state = station.state;
    const accent = stateColour[state];
    this.position.set(rect.x * TILE, rect.y * TILE);

    const body = new Graphics();
    body.roundRect(5, 6, width, height, 6).fill({ color: machineColour.shadow, alpha: 0.4 });
    body.roundRect(0, 0, width, height, 6).fill(machineColour.edge);
    body.roundRect(3, 3, width - 6, height - 6, 4).fill(state === "starved" ? machineColour.bay : machineColour.body);
    body.roundRect(6, 6, width - 12, MACHINE_HEADER * TILE - 8, 3).fill(machineColour.plate);
    body.rect(6, MACHINE_HEADER * TILE - 2, width - 12, 3).fill(accent);
    const bayTop = MACHINE_HEADER * TILE + 4;
    body.roundRect(8, bayTop, width - 16, height - bayTop - 8, 3).fill(machineColour.bay);
    for (const slot of slots) {
      const size = SLOT_SIZE * TILE;
      body
        .roundRect((slot.x - rect.x) * TILE - size / 2, (slot.y - rect.y) * TILE - size / 2, size, size, 3)
        .fill(machineColour.slot)
        .stroke({ width: 1, color: machineColour.slotEdge });
    }
    // Rivets on the corners of the plate.
    for (const [x, y] of [
      [10, height - 5],
      [width - 10, height - 5],
    ] as const) {
      body.circle(x, y, 1.6).fill(machineColour.slotEdge);
    }
    this.addChild(body);

    const edge = new Graphics();
    if (state === "starved") {
      dashedRect(edge, width, height, accent);
    } else {
      edge.roundRect(0, 0, width, height, 6).stroke({ width: state === "running" ? 1.5 : 3.5, color: accent, alpha: state === "running" ? 0.55 : 1 });
    }
    this.addChild(edge);

    const lightY = (MACHINE_HEADER * TILE) / 2 + 2;
    this.addChild(statusLight(state, 18, lightY));
    const stateWord = floorText(STATE_WORD[state], { size: 12, colour: accent, weight: "700", letterSpacing: 0.6 });
    stateWord.anchor.set(0, 0.5);
    stateWord.position.set(32, lightY);
    this.addChild(stateWord);

    const name = floorText(step.name, { size: 16, colour: textColour.strong, weight: "600" });
    name.anchor.set(0, 1);
    name.position.set(1, -5);
    this.addChild(name);

    if (station.lacking_requirement > 0) {
      const lacking = floorText(`⚠ ${station.lacking_requirement} ${lackingWords(step)}`, {
        size: 12,
        colour: textColour.warning,
        weight: "600",
        wrapWidth: width + 8,
      });
      lacking.position.set(1, height + 6);
      this.addChild(lacking);
    }

    this.outline = new Graphics()
      .roundRect(-6, -6, width + 12, height + 12, 9)
      .stroke({ width: 3, color: selectionColour });
    this.outline.visible = false;
    this.addChild(this.outline);
  }

  setSelected(selected: boolean): void {
    this.outline.visible = selected;
  }
}
