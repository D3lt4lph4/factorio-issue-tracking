// The end of a line that ships by train: a concrete platform with a yellow safety edge along its track (under it, or above it
// for a column that flows up), the count of what
// the current iteration's train carries in large figures and its name below, the line's end state beside
// the end of its belt and its last departure beside the platform.
import { Container, Graphics, type Text } from "pixi.js";
import { rocketName } from "../../silo/rocketWords";
import type { ColumnLayout, SiloLayout } from "../layout/line/lineLayout";
import { castTallShadow } from "./castShadow";
import { railColour, TILE } from "./floorPalette";
import { nameText } from "./nameText";
import { outlineBox } from "./outlines";
import { shrinkToWidth } from "./shrinkToWidth";
import { lastLaunchText, writeTextsOnColumn, SILO_COUNT_FONT_SIZE, siloCaptionText, siloCountText } from "./siloTexts";

const SLAB_CORNER_RADIUS: number = 6;

const PAVING_JOINT_PITCH: number = 30;
const PAVING_JOINT_INSET_WIDTH: number = 4;
const PAVING_JOINT_THICKNESS: number = 1;
const PAVING_JOINT_COLOUR: number = 0x000000;
const PAVING_JOINT_OPACITY: number = 0.18;
/** No joint is drawn nearer than this to the bottom of the slab. */
const PAVING_JOINT_BOTTOM_CLEARANCE: number = 14;

const SAFETY_EDGE_INSET_WIDTH: number = 3;
const SAFETY_EDGE_THICKNESS: number = 9;
/** The slanted dark stripes painted on the safety edge: each one's top is `STRIPE_SLANT_WIDTH` to the right of its foot. */
const FIRST_STRIPE_OFFSET_X: number = 6;
const STRIPE_PITCH: number = 14;
const STRIPE_WIDTH: number = 5;
const STRIPE_SLANT_WIDTH: number = 7;
/** No stripe starts nearer than this to the right side of the slab. */
const STRIPE_RIGHT_CLEARANCE: number = 10;
const STRIPE_COLOUR: number = 0x1a1a1a;
const STRIPE_OPACITY: number = 0.75;

/** How far down the slab the middle of the count is, as a share of the slab's height. */
const COUNT_POSITION_SHARE_UNDER_TRACK: number = 0.5;
const COUNT_POSITION_SHARE_ABOVE_TRACK: number = 0.36;
/** The part of the slab's width that the count, or the caption, leaves free, both sides together. */
const WIDTH_BESIDE_COUNT: number = 16;
const WIDTH_BESIDE_CAPTION: number = 14;

const OUTLINE_CORNER_RADIUS: number = 10;

/** A paved slab. */
function drawSlab(g: Graphics, { width, height }: { width: number; height: number }): void {
  castTallShadow(g, { width, height, cornerRadius: SLAB_CORNER_RADIUS });
  g.roundRect(0, 0, width, height, SLAB_CORNER_RADIUS).fill(railColour.platform);
  for (let y: number = PAVING_JOINT_PITCH; y < height - PAVING_JOINT_BOTTOM_CLEARANCE; y += PAVING_JOINT_PITCH) {
    g.rect(PAVING_JOINT_INSET_WIDTH, y, width - 2 * PAVING_JOINT_INSET_WIDTH, PAVING_JOINT_THICKNESS).fill({ color: PAVING_JOINT_COLOUR, alpha: PAVING_JOINT_OPACITY });
  }
}

/** The striped edge on the track's side of the platform. */
function drawSafetyEdge(g: Graphics, { width, height, trackAbove }: { width: number; height: number; trackAbove: boolean }): void {
  const edgeY: number = trackAbove ? SAFETY_EDGE_INSET_WIDTH : height - (SAFETY_EDGE_INSET_WIDTH + SAFETY_EDGE_THICKNESS);
  g.rect(SAFETY_EDGE_INSET_WIDTH, edgeY, width - 2 * SAFETY_EDGE_INSET_WIDTH, SAFETY_EDGE_THICKNESS).fill(railColour.platformEdge);
  for (let x: number = FIRST_STRIPE_OFFSET_X; x < width - STRIPE_RIGHT_CLEARANCE; x += STRIPE_PITCH) {
    g.poly([
      x + STRIPE_SLANT_WIDTH, edgeY,
      x, edgeY + SAFETY_EDGE_THICKNESS,
      x + STRIPE_WIDTH, edgeY + SAFETY_EDGE_THICKNESS,
      x + (STRIPE_SLANT_WIDTH + STRIPE_WIDTH), edgeY,
    ]).fill({ color: STRIPE_COLOUR, alpha: STRIPE_OPACITY });
  }
}

export class TrainPlatform extends Container {
  private readonly pad: Graphics = new Graphics();
  private readonly nameText: Text;
  private readonly countText: Text;
  private matchedWorkItemCount: number | null = null;
  private readonly captionText: Text;
  private readonly departureText: Text;
  private readonly outline: Graphics = new Graphics();
  private readonly hoverOutline: Graphics = new Graphics();
  private featureWorkItemCount: number | null = null;
  layout!: SiloLayout;

  /** `columnLayout` is that of the line of the platform. */
  constructor(siloLayout: SiloLayout, columnLayout: ColumnLayout) {
    super();
    this.nameText = nameText();
    this.countText = siloCountText();
    this.captionText = siloCaptionText();
    this.departureText = lastLaunchText();
    this.outline.visible = false;
    this.hoverOutline.visible = false;
    this.addChild(this.pad, this.nameText, this.countText, this.captionText, this.departureText, this.hoverOutline, this.outline);
    this.update(siloLayout, columnLayout);
  }

  update(siloLayout: SiloLayout, columnLayout: ColumnLayout): void {
    this.layout = siloLayout;
    const { rect, trackAbove }: SiloLayout = siloLayout;
    const width: number = rect.w * TILE;
    const height: number = rect.h * TILE;
    this.position.set(rect.x * TILE, rect.y * TILE);

    const g: Graphics = this.pad.clear();
    drawSlab(g, { width, height });
    drawSafetyEdge(g, { width, height, trackAbove });
    this.placeCount({ width, height, trackAbove });
    writeTextsOnColumn({ nameText: this.nameText, lastLaunchText: this.departureText, siloLayout, columnLayout });

    outlineBox({ selectionOutline: this.outline, hoverOutline: this.hoverOutline }, { width, height, cornerRadius: OUTLINE_CORNER_RADIUS });
    this.writeCount();
  }

  /** The count and its caption, on the side of the platform away from the track. */
  private placeCount({ width, height, trackAbove }: { width: number; height: number; trackAbove: boolean }): void {
    const textX: number = width / 2;
    const countY: number = height * (trackAbove ? COUNT_POSITION_SHARE_UNDER_TRACK : COUNT_POSITION_SHARE_ABOVE_TRACK);
    this.countText.position.set(textX, countY);
    this.captionText.position.set(textX, countY + SILO_COUNT_FONT_SIZE / 2);
    this.captionText.style.wordWrap = true;
    this.captionText.style.wordWrapWidth = width - WIDTH_BESIDE_CAPTION;
  }

  /** Shows what one feature released instead of the train's load; null shows the train again. */
  setFeatureWorkItemCount(featureWorkItemCount: number | null): void {
    this.featureWorkItemCount = featureWorkItemCount;
    this.writeCount();
  }

  /** How many work items of the load are assigned to the selected team member; null when none is selected, and the count is the whole load. */
  setMatchedWorkItemCount(matchedWorkItemCount: number | null): void {
    this.matchedWorkItemCount = matchedWorkItemCount;
    this.writeCount();
  }

  private writeCount(): void {
    const { silo, releasedWorkItemCount }: SiloLayout = this.layout;
    let shownWorkItemCount: number = releasedWorkItemCount;
    let caption: string = "released";
    if (this.featureWorkItemCount !== null) {
      shownWorkItemCount = this.featureWorkItemCount;
      caption = "released of this feature";
    } else if (silo.loading_rocket) {
      shownWorkItemCount = silo.loading_rocket.work_item_count;
      caption = rocketName(silo.loading_rocket);
    }
    if (this.matchedWorkItemCount !== null && this.featureWorkItemCount === null) {
      caption = `of ${shownWorkItemCount}, ${caption}`;
      shownWorkItemCount = this.matchedWorkItemCount;
    }
    this.countText.text = String(shownWorkItemCount);
    shrinkToWidth(this.countText, this.layout.rect.w * TILE - WIDTH_BESIDE_COUNT);
    this.captionText.text = caption;
  }

  setSelected(selected: boolean): void {
    this.outline.visible = selected;
  }

  setHovered(hovered: boolean): void {
    this.hoverOutline.visible = hovered;
  }
}
