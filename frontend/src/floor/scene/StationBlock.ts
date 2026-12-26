// A station in the simplified (zoomed-out) floor: a large block in its state's colour with the step name, how many items it holds, and the state's light shape.
import { Container, Graphics, type Text } from "pixi.js";
import { StationState } from "../../api/servedList/StationState";
import type { StationLayout } from "../layout/line/lineLayout";
import { CENTRE_ANCHOR_SHARE } from "./centreAnchor";
import { floorText } from "./floorText";
import { selectionColour, shadowColour, stateBlockColour, stateColour, textColour, TILE } from "./floorPalette";
import { shrinkToWidth } from "./shrinkToWidth";
import { StatusLight } from "./StatusLight";

/** The block also covers the room above the machine where the detailed floor writes the step name. */
const NAME_ROOM_HEIGHT: number = 0.7;
/** How far the block reaches beyond the machine, on the left and on the right. */
const BLOCK_OVERHANG_WIDTH: number = 4;
const BLOCK_CORNER_RADIUS: number = 10;
const BLOCK_EDGE_THICKNESS: number = 6;
const RUNNING_BLOCK_EDGE_THICKNESS: number = 3;

const SHADOW_OFFSET_X: number = 6;
const SHADOW_OFFSET_Y: number = 8;
const SHADOW_OPACITY: number = 0.5;

const NAME_SIZE: number = 30;
const NAME_TOP: number = 10;
/** Kept free on each side of the step name. */
const NAME_MARGIN_WIDTH: number = 7;

const COUNT_FONT_SIZE: number = 64;
/** Where the middle of the count is, down the height of the block. */
const COUNT_POSITION_SHARE: number = 0.56;
const OF_TEXT_FONT_SIZE: number = 20;
const OF_TEXT_GAP: number = 6;
/** Below the middle of the count, so both texts seem to stand on one baseline. */
const OF_TEXT_OFFSET_Y: number = 14;

const STATUS_LIGHT_SCALE: number = 2.2;
const STATUS_LIGHT_OFFSET_FROM_BOTTOM: number = 24;

const SELECTION_OUTLINE_GAP: number = 8;
const SELECTION_OUTLINE_CORNER_RADIUS: number = 14;
const SELECTION_OUTLINE_THICKNESS: number = 6;

export class StationBlock extends Container {
  private readonly block: Graphics = new Graphics();
  private readonly nameText: Text;
  private readonly countText: Text;
  private readonly ofText: Text;
  private matchedWorkItemCount: number | null = null;
  private readonly statusLight: StatusLight = new StatusLight();
  private readonly outline: Graphics = new Graphics();
  stationLayout!: StationLayout;

  constructor(stationLayout: StationLayout) {
    super();
    this.nameText = floorText({ size: NAME_SIZE, colour: textColour.strong, weight: "700" });
    this.nameText.anchor.set(CENTRE_ANCHOR_SHARE, 0);
    this.countText = floorText({ size: COUNT_FONT_SIZE, colour: textColour.strong, weight: "700" });
    this.countText.anchor.set(CENTRE_ANCHOR_SHARE);
    this.ofText = floorText({ size: OF_TEXT_FONT_SIZE, colour: textColour.strong, weight: "600" });
    this.ofText.anchor.set(0, CENTRE_ANCHOR_SHARE);
    this.statusLight.scale.set(STATUS_LIGHT_SCALE);
    this.outline.visible = false;
    this.addChild(this.block, this.nameText, this.countText, this.ofText, this.statusLight, this.outline);
    this.update(stationLayout);
  }

  update(stationLayout: StationLayout): void {
    this.stationLayout = stationLayout;
    const { rect, stationFloor, step }: StationLayout = stationLayout;
    const stationState: StationState = stationFloor.station_state;
    const width: number = rect.w * TILE + 2 * BLOCK_OVERHANG_WIDTH;
    const height: number = (rect.h + NAME_ROOM_HEIGHT) * TILE;
    this.position.set(rect.x * TILE - BLOCK_OVERHANG_WIDTH, (rect.y - NAME_ROOM_HEIGHT) * TILE);

    this.drawBlock({ width, height, stationState });
    this.writeName(step.name, width);
    this.writeCount();
    this.showStatusLight({ width, height, stationState });
    this.drawSelectionOutline({ width, height });
  }

  private drawBlock({ width, height, stationState }: { width: number; height: number; stationState: StationState }): void {
    this.block.clear();
    this.block.roundRect(SHADOW_OFFSET_X, SHADOW_OFFSET_Y, width, height, BLOCK_CORNER_RADIUS).fill({ color: shadowColour, alpha: SHADOW_OPACITY });
    this.block
      .roundRect(0, 0, width, height, BLOCK_CORNER_RADIUS)
      .fill(stateBlockColour[stationState])
      .stroke({ width: stationState === StationState.Running ? RUNNING_BLOCK_EDGE_THICKNESS : BLOCK_EDGE_THICKNESS, color: stateColour[stationState] });
  }

  private writeName(stepName: string, width: number): void {
    this.nameText.text = stepName;
    shrinkToWidth(this.nameText, width - 2 * NAME_MARGIN_WIDTH);
    this.nameText.position.set(width / 2, NAME_TOP);
  }

  private showStatusLight({ width, height, stationState }: { width: number; height: number; stationState: StationState }): void {
    this.statusLight.update(stationState);
    this.statusLight.position.set(width / 2, height - STATUS_LIGHT_OFFSET_FROM_BOTTOM);
  }

  private drawSelectionOutline({ width, height }: { width: number; height: number }): void {
    this.outline
      .clear()
      .roundRect(-SELECTION_OUTLINE_GAP, -SELECTION_OUTLINE_GAP, width + 2 * SELECTION_OUTLINE_GAP, height + 2 * SELECTION_OUTLINE_GAP, SELECTION_OUTLINE_CORNER_RADIUS)
      .stroke({ width: SELECTION_OUTLINE_THICKNESS, color: selectionColour });
  }

  /** How many of the station's items match the active filters; null when no filter is on, and the block shows them all. */
  setMatchedWorkItemCount(matchedWorkItemCount: number | null): void {
    this.matchedWorkItemCount = matchedWorkItemCount;
    this.writeCount();
  }

  private writeCount(): void {
    const { rect, stationFloor }: StationLayout = this.stationLayout;
    const width: number = rect.w * TILE + 2 * BLOCK_OVERHANG_WIDTH;
    const height: number = (rect.h + NAME_ROOM_HEIGHT) * TILE;
    this.countText.text = String(this.matchedWorkItemCount ?? stationFloor.floor_work_items.length);
    this.ofText.text = this.matchedWorkItemCount === null ? "" : `of ${stationFloor.floor_work_items.length}`;
    // The two together stay centred on the block.
    const gap: number = this.matchedWorkItemCount === null ? 0 : OF_TEXT_GAP;
    const left: number = (width - this.countText.width - gap - this.ofText.width) / 2;
    this.countText.position.set(left + this.countText.width / 2, height * COUNT_POSITION_SHARE);
    this.ofText.position.set(left + this.countText.width + gap, height * COUNT_POSITION_SHARE + OF_TEXT_OFFSET_Y);
  }

  setSelected(selected: boolean): void {
    this.outline.visible = selected;
  }
}
