// A station in the simplified (zoomed-out) floor: a large block in its state's colour with the step name, how many items it holds, and the state's light shape.
import { Container, Graphics, type Text } from "pixi.js";
import type { StationLayout } from "../layout/line/lineLayout";
import { floorText } from "./floorText";
import { selectionColour, stateBlockColour, stateColour, textColour, TILE } from "./floorPalette";
import { StatusLight } from "./StatusLight";

/** The block also covers the room above the machine where the detailed floor writes the step name. */
const NAME_ROOM_HEIGHT = 0.7;
/** How far the block reaches beyond the machine, on the left and on the right. */
const BLOCK_OVERHANG_WIDTH = 4;
const BLOCK_CORNER_RADIUS = 10;
const BLOCK_EDGE_THICKNESS = 6;
const RUNNING_BLOCK_EDGE_THICKNESS = 3;

const SHADOW_COLOUR = 0x000000;
const SHADOW_OFFSET_X = 6;
const SHADOW_OFFSET_Y = 8;
const SHADOW_OPACITY = 0.5;

/** Of a text anchored by its middle. */
const CENTRE_ANCHOR_SHARE = 0.5;

const NAME_SIZE = 30;
const NAME_TOP = 10;
/** Kept free on each side of the step name. */
const NAME_MARGIN_WIDTH = 7;

const COUNT_FONT_SIZE = 64;
/** Where the middle of the count is, down the height of the block. */
const COUNT_POSITION_SHARE = 0.56;
const OF_TEXT_FONT_SIZE = 20;
const OF_TEXT_GAP = 6;
/** Below the middle of the count, so both texts seem to stand on one baseline. */
const OF_TEXT_OFFSET_Y = 14;

const STATUS_LIGHT_SCALE = 2.2;
const STATUS_LIGHT_OFFSET_FROM_BOTTOM = 24;

const SELECTION_OUTLINE_GAP = 8;
const SELECTION_OUTLINE_CORNER_RADIUS = 14;
const SELECTION_OUTLINE_THICKNESS = 6;

export class StationBlock extends Container {
  private readonly block = new Graphics();
  private readonly nameText: Text;
  private readonly count: Text;
  private readonly ofText: Text;
  private matchedCount: number | null = null;
  private readonly statusLight = new StatusLight();
  private readonly outline = new Graphics();
  stationLayout!: StationLayout;

  constructor(stationLayout: StationLayout) {
    super();
    this.nameText = floorText({ size: NAME_SIZE, colour: textColour.strong, weight: "700" });
    this.nameText.anchor.set(CENTRE_ANCHOR_SHARE, 0);
    this.count = floorText({ size: COUNT_FONT_SIZE, colour: textColour.strong, weight: "700" });
    this.count.anchor.set(CENTRE_ANCHOR_SHARE);
    this.ofText = floorText({ size: OF_TEXT_FONT_SIZE, colour: textColour.strong, weight: "600" });
    this.ofText.anchor.set(0, CENTRE_ANCHOR_SHARE);
    this.statusLight.scale.set(STATUS_LIGHT_SCALE);
    this.outline.visible = false;
    this.addChild(this.block, this.nameText, this.count, this.ofText, this.statusLight, this.outline);
    this.update(stationLayout);
  }

  update(stationLayout: StationLayout): void {
    this.stationLayout = stationLayout;
    const { rect, station, step } = stationLayout;
    const stationState = station.station_state;
    const width = rect.w * TILE + 2 * BLOCK_OVERHANG_WIDTH;
    const height = (rect.h + NAME_ROOM_HEIGHT) * TILE;
    this.position.set(rect.x * TILE - BLOCK_OVERHANG_WIDTH, (rect.y - NAME_ROOM_HEIGHT) * TILE);

    this.block.clear();
    this.block.roundRect(SHADOW_OFFSET_X, SHADOW_OFFSET_Y, width, height, BLOCK_CORNER_RADIUS).fill({ color: SHADOW_COLOUR, alpha: SHADOW_OPACITY });
    this.block
      .roundRect(0, 0, width, height, BLOCK_CORNER_RADIUS)
      .fill(stateBlockColour[stationState])
      .stroke({ width: stationState === "running" ? RUNNING_BLOCK_EDGE_THICKNESS : BLOCK_EDGE_THICKNESS, color: stateColour[stationState] });

    this.nameText.text = step.name;
    this.nameText.scale.set(1);
    const roomWidth = width - 2 * NAME_MARGIN_WIDTH;
    if (this.nameText.width > roomWidth) {
      this.nameText.scale.set(roomWidth / this.nameText.width);
    }
    this.nameText.position.set(width / 2, NAME_TOP);
    this.writeCount();
    this.statusLight.update(stationState);
    this.statusLight.position.set(width / 2, height - STATUS_LIGHT_OFFSET_FROM_BOTTOM);
    this.outline
      .clear()
      .roundRect(-SELECTION_OUTLINE_GAP, -SELECTION_OUTLINE_GAP, width + 2 * SELECTION_OUTLINE_GAP, height + 2 * SELECTION_OUTLINE_GAP, SELECTION_OUTLINE_CORNER_RADIUS)
      .stroke({ width: SELECTION_OUTLINE_THICKNESS, color: selectionColour });
  }

  /** How many of the station's items match the active filters; null when no filter is on, and the block shows them all. */
  setMatched(matchedCount: number | null): void {
    this.matchedCount = matchedCount;
    this.writeCount();
  }

  private writeCount(): void {
    const { rect, station } = this.stationLayout;
    const width = rect.w * TILE + 2 * BLOCK_OVERHANG_WIDTH;
    const height = (rect.h + NAME_ROOM_HEIGHT) * TILE;
    this.count.text = String(this.matchedCount ?? station.floor_items.length);
    this.ofText.text = this.matchedCount === null ? "" : `of ${station.floor_items.length}`;
    // The two together stay centred on the block.
    const gap = this.matchedCount === null ? 0 : OF_TEXT_GAP;
    const left = (width - this.count.width - gap - this.ofText.width) / 2;
    this.count.position.set(left + this.count.width / 2, height * COUNT_POSITION_SHARE);
    this.ofText.position.set(left + this.count.width + gap, height * COUNT_POSITION_SHARE + OF_TEXT_OFFSET_Y);
  }

  setSelected(selected: boolean): void {
    this.outline.visible = selected;
  }
}
