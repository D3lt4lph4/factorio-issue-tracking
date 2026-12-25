// A station drawn as a machine: its body (MachineBody), status light and state word, the rotor that turns while it works, the beacon of a bottleneck,
// the output gate of a blocked station, the step name above and, when items lack a requirement, how many below. Starved machines are dimmed and still;
// idle ones (empty while their storage holds work) are still but not dimmed.
import { Container, Graphics, type Text } from "pixi.js";
import type { StationState } from "../../api/generated/StationState";
import { lackingWords } from "../../station/stationExplanation";
import { MACHINE_HEADER_HEIGHT } from "../layout/floorMeasures";
import type { Point, Size } from "../layout/geometry";
import type { StationLayout } from "../layout/line/lineLayout";
import { Beacon } from "./Beacon";
import { floorText } from "./floorText";
import { hoverColour, selectionColour, stateColour, textColour, TILE } from "./floorPalette";
import { drawMachineBody, silhouetteIndexOf } from "./MachineBody";
import { MachineRotor } from "./MachineRotor";
import { OutputGate } from "./OutputGate";
import { StatusLight } from "./StatusLight";

const STATE_WORD: Record<StationState, string> = {
  running: "RUNNING",
  bottleneck: "BOTTLENECK",
  blocked: "BLOCKED",
  starved: "STARVED",
  idle: "IDLE",
};

/** Where the step name's baseline sits above the body, leaving room for what stands on the roof. */
const NAME_GAP_ABOVE = 22;

function dashedRect(graphics: Graphics, { width, height }: Size, colour: number): void {
  const dashLength = 7;
  const gap = 5;
  const side = (fromPoint: Point, toPoint: Point) => {
    const length = Math.hypot(toPoint.x - fromPoint.x, toPoint.y - fromPoint.y);
    for (let startDistance = 0; startDistance < length; startDistance += dashLength + gap) {
      const endDistance = Math.min(startDistance + dashLength, length);
      graphics
        .moveTo(fromPoint.x + ((toPoint.x - fromPoint.x) * startDistance) / length, fromPoint.y + ((toPoint.y - fromPoint.y) * startDistance) / length)
        .lineTo(fromPoint.x + ((toPoint.x - fromPoint.x) * endDistance) / length, fromPoint.y + ((toPoint.y - fromPoint.y) * endDistance) / length);
    }
  };
  const topLeft = { x: 0, y: 0 };
  const topRight = { x: width, y: 0 };
  const bottomRight = { x: width, y: height };
  const bottomLeft = { x: 0, y: height };
  side(topLeft, topRight);
  side(topRight, bottomRight);
  side(bottomRight, bottomLeft);
  side(bottomLeft, topLeft);
  graphics.stroke({ width: 2, color: colour });
}

export class Machine extends Container {
  private readonly body = new Graphics();
  private readonly edge = new Graphics();
  private readonly statusLight = new StatusLight();
  private readonly stateWord: Text;
  private readonly machineRotor = new MachineRotor();
  private readonly beacon = new Beacon();
  private readonly outputGate = new OutputGate();
  private readonly nameText: Text;
  private readonly lacking: Text;
  private readonly outline = new Graphics();
  private readonly hoverOutline = new Graphics();
  private stationState: StationState = "starved";
  layout!: StationLayout;

  constructor(stationLayout: StationLayout) {
    super();
    this.stateWord = floorText({ size: 11, colour: textColour.strong, weight: "700", letterSpacing: 0.6 });
    this.stateWord.anchor.set(0, 0.5);
    this.nameText = floorText({ size: 16, colour: textColour.strong, weight: "600" });
    this.nameText.anchor.set(0, 1);
    this.lacking = floorText({ size: 12, colour: textColour.warning, weight: "600", wrapWidth: 4 * TILE });
    this.outline.visible = false;
    this.hoverOutline.visible = false;
    this.addChild(this.body, this.edge, this.machineRotor, this.beacon, this.outputGate, this.statusLight, this.stateWord, this.nameText, this.lacking, this.hoverOutline, this.outline);
    this.update(stationLayout);
  }

  update(stationLayout: StationLayout): void {
    this.layout = stationLayout;
    const { rect, station, step, slots, lineIndex } = stationLayout;
    const width = rect.w * TILE;
    const height = rect.h * TILE;
    const stationState = station.station_state;
    this.stationState = stationState;
    const accentColour = stateColour[stationState];
    this.position.set(rect.x * TILE, rect.y * TILE);

    const bodySlotPoints = slots.map((slot) => ({ x: (slot.x - rect.x) * TILE, y: (slot.y - rect.y) * TILE }));
    drawMachineBody(this.body, { width, height, silhouetteIndex: silhouetteIndexOf(lineIndex), stationState, slotPoints: bodySlotPoints });
    this.body.alpha = stationState === "starved" ? 0.8 : 1;

    this.edge.clear();
    if (stationState === "starved") {
      dashedRect(this.edge, { width, height }, accentColour);
    } else {
      const strong = stationState !== "running" && stationState !== "idle";
      this.edge.roundRect(-1, -1, width + 2, height + 2, 6).stroke({ width: strong ? 3.5 : 1.5, color: accentColour, alpha: strong ? 1 : 0.6 });
    }

    const headerMiddle = (MACHINE_HEADER_HEIGHT * TILE) / 2 + 1;
    this.statusLight.update(stationState);
    this.statusLight.position.set(17, headerMiddle);
    this.stateWord.text = STATE_WORD[stationState];
    this.stateWord.style.fill = accentColour;
    this.stateWord.position.set(30, headerMiddle);

    this.machineRotor.position.set(width - 16, 0);
    this.machineRotor.setSpinning(stationState === "running" || stationState === "bottleneck", stationState === "starved");
    this.beacon.visible = stationState === "bottleneck";
    this.beacon.position.set(width - 42, -4);
    this.outputGate.visible = stationState === "blocked";
    this.outputGate.position.set(width + 2, height / 2);

    this.nameText.text = step.name;
    this.nameText.position.set(1, -NAME_GAP_ABOVE + 2);
    this.lacking.visible = station.work_item_count_lacking_requirement > 0;
    if (this.lacking.visible) {
      this.lacking.text = `⚠ ${station.work_item_count_lacking_requirement} ${lackingWords(step)}`;
      this.lacking.style.wordWrapWidth = width + 8;
      this.lacking.position.set(1, height + 6);
    }

    this.outline.clear().roundRect(-7, -7, width + 14, height + 14, 9).stroke({ width: 3, color: selectionColour });
    this.hoverOutline.clear().roundRect(-6, -6, width + 12, height + 12, 9).stroke({ width: 2, color: hoverColour, alpha: 0.75 });
  }

  setSelected(selected: boolean): void {
    this.outline.visible = selected;
  }

  setHovered(hovered: boolean): void {
    this.hoverOutline.visible = hovered;
  }

  /** `seconds` is the scene's running time. */
  animate(deltaMs: number, seconds: number): void {
    this.machineRotor.advance(deltaMs);
    this.statusLight.animate(seconds);
    if (this.stationState === "bottleneck") {
      this.beacon.animate(seconds);
    }
  }

  /** Still, for reduced motion. */
  rest(): void {
    this.statusLight.rest();
    this.beacon.rest();
  }
}
