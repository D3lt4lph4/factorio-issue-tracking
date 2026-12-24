// A station in the simplified (zoomed-out) floor: a large block in its state's colour with the step name, how many items it holds, and the state's light shape.
import { Container, Graphics, type Text } from "pixi.js";
import type { StationLayout } from "../layout/line/lineLayout";
import { floorText } from "./floorText";
import { selectionColour, stateBlockColour, stateColour, textColour, TILE } from "./floorPalette";
import { StatusLight } from "./StatusLight";

/** The block also covers the room above the machine where the detailed floor writes the step name. */
const ABOVE = 0.7;
const NAME_SIZE = 30;

export class StationBlock extends Container {
  private readonly block = new Graphics();
  private readonly nameText: Text;
  private readonly count: Text;
  private readonly ofText: Text;
  private matched: number | null = null;
  private readonly light = new StatusLight();
  private readonly outline = new Graphics();
  layout!: StationLayout;

  constructor(layout: StationLayout) {
    super();
    this.nameText = floorText({ size: NAME_SIZE, colour: textColour.strong, weight: "700" });
    this.nameText.anchor.set(0.5, 0);
    this.count = floorText({ size: 64, colour: textColour.strong, weight: "700" });
    this.count.anchor.set(0.5);
    this.ofText = floorText({ size: 20, colour: textColour.strong, weight: "600" });
    this.ofText.anchor.set(0, 0.5);
    this.light.scale.set(2.2);
    this.outline.visible = false;
    this.addChild(this.block, this.nameText, this.count, this.ofText, this.light, this.outline);
    this.update(layout);
  }

  update(layout: StationLayout): void {
    this.layout = layout;
    const { rect, station, step } = layout;
    const state = station.station_state;
    const width = rect.w * TILE + 8;
    const height = (rect.h + ABOVE) * TILE;
    this.position.set(rect.x * TILE - 4, (rect.y - ABOVE) * TILE);

    this.block.clear();
    this.block.roundRect(6, 8, width, height, 10).fill({ color: 0x000000, alpha: 0.5 });
    this.block.roundRect(0, 0, width, height, 10).fill(stateBlockColour[state]).stroke({ width: state === "running" ? 3 : 6, color: stateColour[state] });

    this.nameText.text = step.name;
    this.nameText.scale.set(1);
    const room = width - 14;
    if (this.nameText.width > room) {
      this.nameText.scale.set(room / this.nameText.width);
    }
    this.nameText.position.set(width / 2, 10);
    this.writeCount();
    this.light.update(state);
    this.light.position.set(width / 2, height - 24);
    this.outline.clear().roundRect(-8, -8, width + 16, height + 16, 14).stroke({ width: 6, color: selectionColour });
  }

  /** How many of the station's items match the active filters; null when no filter is on, and the block shows them all. */
  setMatched(matched: number | null): void {
    this.matched = matched;
    this.writeCount();
  }

  private writeCount(): void {
    const { rect, station } = this.layout;
    const width = rect.w * TILE + 8;
    const height = (rect.h + ABOVE) * TILE;
    this.count.text = String(this.matched ?? station.floor_items.length);
    this.ofText.text = this.matched === null ? "" : `of ${station.floor_items.length}`;
    // The two together stay centred on the block.
    const gap = this.matched === null ? 0 : 6;
    const left = (width - this.count.width - gap - this.ofText.width) / 2;
    this.count.position.set(left + this.count.width / 2, height * 0.56);
    this.ofText.position.set(left + this.count.width + gap, height * 0.56 + 14);
  }

  setSelected(selected: boolean): void {
    this.outline.visible = selected;
  }
}
