// A station drawn as a machine: its body (MachineBody), status light and state word, the rotor that turns while it works, the beacon of a bottleneck,
// the output gate of a blocked station, the step name above and, when items lack a requirement, how many: below it on a row, right of it on a column. Starved machines are dimmed and still;
// idle ones (empty while their storage holds work) are still but not dimmed.
import { Container, Graphics, type Text } from "pixi.js";
import { StationState } from "../../api/servedList/StationState";
import { lackingWords } from "../../station/stationExplanation";
import { MACHINE_HEADER_HEIGHT } from "../layout/floorMeasures";
import type { Point, Size } from "../layout/geometry";
import type { ColumnLayout, StationLayout } from "../layout/line/lineLayout";
import { Beacon } from "./Beacon";
import { CENTRE_ANCHOR_SHARE } from "./centreAnchor";
import { floorText } from "./floorText";
import { stateColour, textColour, TILE } from "./floorPalette";
import { drawMachineBody, silhouetteIndexOf } from "./MachineBody";
import { MachineRotor } from "./MachineRotor";
import { writeNameBesideBelt } from "./nameBesideBelt";
import { nameText } from "./nameText";
import { outlineBox } from "./outlines";
import { OutputGate } from "./OutputGate";
import { StatusLight } from "./StatusLight";
import { writeBesideColumnPart } from "./textBesideColumnPart";

const STATE_WORD: Record<StationState, string> = {
  [StationState.Running]: "RUNNING",
  [StationState.Bottleneck]: "BOTTLENECK",
  [StationState.Blocked]: "BLOCKED",
  [StationState.Starved]: "STARVED",
  [StationState.Idle]: "IDLE",
};

const STARVED_BODY_OPACITY: number = 0.8;

const DASHED_EDGE_THICKNESS: number = 2;
const EDGE_OUTSET_WIDTH: number = 1;
const EDGE_CORNER_RADIUS: number = 6;
const EDGE_THICKNESS: number = 1.5;
const EDGE_OPACITY: number = 0.6;
/** The edge of a station whose state calls for attention. */
const STRONG_EDGE_THICKNESS: number = 3.5;

/** How far below the middle of the header the status light and the state word are centred. */
const HEADER_CONTENT_OFFSET_Y: number = 1;
const STATUS_LIGHT_CENTRE_X: number = 17;
const STATE_WORD_LEFT: number = 30;
const STATE_WORD_FONT_SIZE: number = 11;
const STATE_WORD_LETTER_SPACING_WIDTH: number = 0.6;

const ROTOR_OFFSET_FROM_RIGHT: number = 16;
const BEACON_OFFSET_FROM_RIGHT: number = 42;
const BEACON_OFFSET_Y: number = -4;
const GATE_GAP: number = 2;

/** Of the texts above and below the body, on a row. */
const CAPTION_LEFT: number = 1;

/** Where the step name's baseline sits above the body, leaving room for what stands on the roof. */
const NAME_GAP_ABOVE: number = 22;
/** From the baseline of the step name down to the bottom of its text box. */
const NAME_DESCENT_HEIGHT: number = 2;
const NAME_BOTTOM_Y: number = -NAME_GAP_ABOVE + NAME_DESCENT_HEIGHT;

const LACKING_FONT_SIZE: number = 12;
/** Until the first update sets it from the width of the body. */
const LACKING_INITIAL_WRAP_WIDTH_IN_TILES: number = 4;
const LACKING_WRAP_OVERHANG_WIDTH: number = 8;
const LACKING_GAP_BELOW_BODY: number = 6;
/** On a column. The output gate of a blocked station stands between the body and the text. */
const LACKING_GAP_BESIDE_BODY: number = 12;
const LACKING_TOP_BESIDE_BODY: number = 4;

const OUTLINE_CORNER_RADIUS: number = 9;

function dashedRect(graphics: Graphics, { width, height }: Size, colour: number): void {
  const dashLength: number = 7;
  const gap: number = 5;
  const side = (fromPoint: Point, toPoint: Point): void => {
    const length: number = Math.hypot(toPoint.x - fromPoint.x, toPoint.y - fromPoint.y);
    for (let startDistance: number = 0; startDistance < length; startDistance += dashLength + gap) {
      const endDistance: number = Math.min(startDistance + dashLength, length);
      graphics
        .moveTo(fromPoint.x + ((toPoint.x - fromPoint.x) * startDistance) / length, fromPoint.y + ((toPoint.y - fromPoint.y) * startDistance) / length)
        .lineTo(fromPoint.x + ((toPoint.x - fromPoint.x) * endDistance) / length, fromPoint.y + ((toPoint.y - fromPoint.y) * endDistance) / length);
    }
  };
  const topLeft: Point = { x: 0, y: 0 };
  const topRight: Point = { x: width, y: 0 };
  const bottomRight: Point = { x: width, y: height };
  const bottomLeft: Point = { x: 0, y: height };
  side(topLeft, topRight);
  side(topRight, bottomRight);
  side(bottomRight, bottomLeft);
  side(bottomLeft, topLeft);
  graphics.stroke({ width: DASHED_EDGE_THICKNESS, color: colour });
}

export class Machine extends Container {
  private readonly body: Graphics = new Graphics();
  private readonly edge: Graphics = new Graphics();
  private readonly statusLight: StatusLight = new StatusLight();
  private readonly stateWord: Text;
  private readonly machineRotor: MachineRotor = new MachineRotor();
  private readonly beacon: Beacon = new Beacon();
  private readonly outputGate: OutputGate = new OutputGate();
  private readonly nameText: Text;
  private readonly lacking: Text;
  private readonly outline: Graphics = new Graphics();
  private readonly hoverOutline: Graphics = new Graphics();
  private stationState: StationState = StationState.Starved;
  layout!: StationLayout;

  constructor(stationLayout: StationLayout, columnLayout: ColumnLayout | null) {
    super();
    this.stateWord = floorText({ size: STATE_WORD_FONT_SIZE, colour: textColour.strong, weight: "700", letterSpacing: STATE_WORD_LETTER_SPACING_WIDTH });
    this.stateWord.anchor.set(0, CENTRE_ANCHOR_SHARE);
    this.nameText = nameText();
    this.lacking = floorText({ size: LACKING_FONT_SIZE, colour: textColour.warning, weight: "600", wrapWidth: LACKING_INITIAL_WRAP_WIDTH_IN_TILES * TILE });
    this.outline.visible = false;
    this.hoverOutline.visible = false;
    this.addChild(this.body, this.edge, this.machineRotor, this.beacon, this.outputGate, this.statusLight, this.stateWord, this.nameText, this.lacking, this.hoverOutline, this.outline);
    this.update(stationLayout, columnLayout);
  }

  /** `columnLayout` is that of the line of the station; null when the line is a row. */
  update(stationLayout: StationLayout, columnLayout: ColumnLayout | null): void {
    this.layout = stationLayout;
    const { rect, stationFloor }: StationLayout = stationLayout;
    const width: number = rect.w * TILE;
    const height: number = rect.h * TILE;
    this.stationState = stationFloor.station_state;
    this.position.set(rect.x * TILE, rect.y * TILE);

    this.drawBody(stationLayout);
    this.drawStateEdge({ width, height });
    this.showStateHeader();
    this.showRoofParts(width);
    this.showOutputGate({ width, height });
    this.writeTexts(columnLayout);

    outlineBox({ selectionOutline: this.outline, hoverOutline: this.hoverOutline }, { width, height, cornerRadius: OUTLINE_CORNER_RADIUS });
  }

  private drawBody({ rect, slots, lineIndex }: StationLayout): void {
    const bodySlotPoints: Point[] = slots.map((slot: Point): Point => ({ x: (slot.x - rect.x) * TILE, y: (slot.y - rect.y) * TILE }));
    drawMachineBody(this.body, { width: rect.w * TILE, height: rect.h * TILE, silhouetteIndex: silhouetteIndexOf(lineIndex), stationState: this.stationState, slotPoints: bodySlotPoints });
    this.body.alpha = this.stationState === StationState.Starved ? STARVED_BODY_OPACITY : 1;
  }

  /** The edge in the state's colour around the machine; dashed when it is starved. */
  private drawStateEdge({ width, height }: { width: number; height: number }): void {
    const stationState: StationState = this.stationState;
    const accentColour: number = stateColour[stationState];
    this.edge.clear();
    if (stationState === StationState.Starved) {
      dashedRect(this.edge, { width, height }, accentColour);
    } else {
      const isStrongEdge: boolean = stationState !== StationState.Running && stationState !== StationState.Idle;
      this.edge
        .roundRect(-EDGE_OUTSET_WIDTH, -EDGE_OUTSET_WIDTH, width + 2 * EDGE_OUTSET_WIDTH, height + 2 * EDGE_OUTSET_WIDTH, EDGE_CORNER_RADIUS)
        .stroke({ width: isStrongEdge ? STRONG_EDGE_THICKNESS : EDGE_THICKNESS, color: accentColour, alpha: isStrongEdge ? 1 : EDGE_OPACITY });
    }
  }

  /** The status light and the state's word. */
  private showStateHeader(): void {
    const headerMiddle: number = (MACHINE_HEADER_HEIGHT * TILE) / 2 + HEADER_CONTENT_OFFSET_Y;
    this.statusLight.update(this.stationState);
    this.statusLight.position.set(STATUS_LIGHT_CENTRE_X, headerMiddle);
    this.stateWord.text = STATE_WORD[this.stationState];
    this.stateWord.style.fill = stateColour[this.stationState];
    this.stateWord.position.set(STATE_WORD_LEFT, headerMiddle);
  }

  private showRoofParts(width: number): void {
    const stationState: StationState = this.stationState;
    this.machineRotor.position.set(width - ROTOR_OFFSET_FROM_RIGHT, 0);
    this.machineRotor.setSpinning(stationState === StationState.Running || stationState === StationState.Bottleneck, stationState === StationState.Starved);
    this.beacon.visible = stationState === StationState.Bottleneck;
    this.beacon.position.set(width - BEACON_OFFSET_FROM_RIGHT, BEACON_OFFSET_Y);
  }

  private showOutputGate({ width, height }: { width: number; height: number }): void {
    this.outputGate.visible = this.stationState === StationState.Blocked;
    this.outputGate.position.set(width + GATE_GAP, height / 2);
  }

  private writeTexts(columnLayout: ColumnLayout | null): void {
    this.lacking.visible = this.layout.stationFloor.work_item_count_lacking_requirement > 0;
    if (columnLayout === null) {
      this.writeTextsOnRow();
    } else {
      this.writeTextsOnColumn(columnLayout);
    }
  }

  private writeTextsOnRow(): void {
    const { rect, step }: StationLayout = this.layout;
    this.nameText.text = step.name;
    this.nameText.scale.set(1);
    this.nameText.position.set(CAPTION_LEFT, NAME_BOTTOM_Y);
    if (this.lacking.visible) {
      this.lacking.text = this.lackingSentence();
      this.lacking.scale.set(1);
      this.lacking.style.wordWrapWidth = rect.w * TILE + LACKING_WRAP_OVERHANG_WIDTH;
      this.lacking.position.set(CAPTION_LEFT, rect.h * TILE + LACKING_GAP_BELOW_BODY);
    }
  }

  /** Clear of the belts, which touch the machine above and below. */
  private writeTextsOnColumn(columnLayout: ColumnLayout): void {
    const { rect, step }: StationLayout = this.layout;
    writeNameBesideBelt({ nameText: this.nameText, name: step.name, partRect: rect, columnLayout, nameBottomY: NAME_BOTTOM_Y });
    if (this.lacking.visible) {
      writeBesideColumnPart({ text: this.lacking, words: this.lackingSentence(), roomHeight: rect.h * TILE - 2 * LACKING_TOP_BESIDE_BODY });
      this.lacking.position.set(rect.w * TILE + LACKING_GAP_BESIDE_BODY, LACKING_TOP_BESIDE_BODY);
    }
  }

  private lackingSentence(): string {
    const { stationFloor, step }: StationLayout = this.layout;
    return `⚠ ${stationFloor.work_item_count_lacking_requirement} ${lackingWords(step)}`;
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
    if (this.stationState === StationState.Bottleneck) {
      this.beacon.animate(seconds);
    }
  }

  /** Still, for reduced motion. */
  rest(): void {
    this.statusLight.rest();
    this.beacon.rest();
  }
}
