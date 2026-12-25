// The end of a line that ships by train: a concrete platform with a yellow safety edge along its track (under it, or above it
// for a column that flows up), the count of what
// the current iteration's train carries in large figures and its name below, the line's end state above and its last departure under.
import { Container, Graphics, type Text } from "pixi.js";
import { launchLines, rocketName } from "../../silo/rocketWords";
import type { SiloLayout } from "../layout/line/lineLayout";
import { floorText } from "./floorText";
import { hoverColour, railColour, selectionColour, textColour, TILE } from "./floorPalette";

const NAME_FONT_SIZE = 16;
const COUNT_SIZE = 36;
const CAPTION_FONT_SIZE = 11;
const DEPARTURE_FONT_SIZE = 12;
/** The share of a text's width or height at which it is anchored: its centre. */
const CENTRE_ANCHOR_SHARE = 0.5;

const SLAB_CORNER_RADIUS = 6;
const SHADOW_OFFSET_X = 5;
const SHADOW_OFFSET_Y = 7;
const SHADOW_COLOUR = 0x000000;
const SHADOW_OPACITY = 0.45;

const PAVING_JOINT_PITCH = 30;
const PAVING_JOINT_INSET_WIDTH = 4;
const PAVING_JOINT_THICKNESS = 1;
const PAVING_JOINT_COLOUR = 0x000000;
const PAVING_JOINT_OPACITY = 0.18;
/** No joint is drawn nearer than this to the bottom of the slab. */
const PAVING_JOINT_BOTTOM_CLEARANCE = 14;

const SAFETY_EDGE_INSET_WIDTH = 3;
const SAFETY_EDGE_THICKNESS = 9;
/** The slanted dark stripes painted on the safety edge: each one's top is `STRIPE_SLANT_WIDTH` to the right of its foot. */
const FIRST_STRIPE_OFFSET_X = 6;
const STRIPE_PITCH = 14;
const STRIPE_WIDTH = 5;
const STRIPE_SLANT_WIDTH = 7;
/** No stripe starts nearer than this to the right side of the slab. */
const STRIPE_RIGHT_CLEARANCE = 10;
const STRIPE_COLOUR = 0x1a1a1a;
const STRIPE_OPACITY = 0.75;

const NAME_OFFSET_X = 1;
const NAME_GAP_ABOVE_SLAB = 4;
/** From the bottom of the slab to the bottom of the name written under it. */
const NAME_BOTTOM_DISTANCE_UNDER_SLAB = 20;
/** How far down the slab the middle of the count is, as a share of the slab's height. */
const COUNT_POSITION_SHARE_UNDER_TRACK = 0.5;
const COUNT_POSITION_SHARE_ABOVE_TRACK = 0.36;
/** The part of the slab's width that the count, or the caption, leaves free, both sides together. */
const WIDTH_BESIDE_COUNT = 16;
const WIDTH_BESIDE_CAPTION = 14;
const DEPARTURE_GAP_BESIDE_SLAB = 8;
const DEPARTURE_OFFSET_FROM_TOP = 4;
const DEPARTURE_OFFSET_FROM_BOTTOM = 18;

const OUTLINE_CORNER_RADIUS = 10;
const SELECTION_OUTLINE_GAP = 7;
const SELECTION_OUTLINE_THICKNESS = 3;
const HOVER_OUTLINE_GAP = 6;
const HOVER_OUTLINE_THICKNESS = 2;
const HOVER_OUTLINE_OPACITY = 0.75;

export class TrainPlatform extends Container {
  private readonly pad = new Graphics();
  private readonly nameText: Text;
  private readonly countText: Text;
  private matchedCount: number | null = null;
  private readonly captionText: Text;
  private readonly departureText: Text;
  private readonly outline = new Graphics();
  private readonly hoverOutline = new Graphics();
  private featureCount: number | null = null;
  layout!: SiloLayout;

  constructor(siloLayout: SiloLayout) {
    super();
    this.nameText = floorText({ size: NAME_FONT_SIZE, colour: textColour.strong, weight: "600" });
    this.nameText.anchor.set(0, 1);
    this.countText = floorText({ size: COUNT_SIZE, colour: textColour.strong, weight: "700" });
    this.countText.anchor.set(CENTRE_ANCHOR_SHARE);
    this.captionText = floorText({ size: CAPTION_FONT_SIZE, colour: textColour.muted, weight: "600", align: "center" });
    this.captionText.anchor.set(CENTRE_ANCHOR_SHARE, 0);
    this.departureText = floorText({ size: DEPARTURE_FONT_SIZE, colour: textColour.muted });
    this.outline.visible = false;
    this.hoverOutline.visible = false;
    this.addChild(this.pad, this.nameText, this.countText, this.captionText, this.departureText, this.hoverOutline, this.outline);
    this.update(siloLayout);
  }

  update(siloLayout: SiloLayout): void {
    this.layout = siloLayout;
    const { rect, silo } = siloLayout;
    const width = rect.w * TILE;
    const height = rect.h * TILE;
    this.position.set(rect.x * TILE, rect.y * TILE);

    const g = this.pad.clear();
    g.roundRect(SHADOW_OFFSET_X, SHADOW_OFFSET_Y, width, height, SLAB_CORNER_RADIUS).fill({ color: SHADOW_COLOUR, alpha: SHADOW_OPACITY });
    g.roundRect(0, 0, width, height, SLAB_CORNER_RADIUS).fill(railColour.platform);
    for (let y = PAVING_JOINT_PITCH; y < height - PAVING_JOINT_BOTTOM_CLEARANCE; y += PAVING_JOINT_PITCH) {
      g.rect(PAVING_JOINT_INSET_WIDTH, y, width - 2 * PAVING_JOINT_INSET_WIDTH, PAVING_JOINT_THICKNESS).fill({ color: PAVING_JOINT_COLOUR, alpha: PAVING_JOINT_OPACITY });
    }
    const edgeY = siloLayout.trackAbove ? SAFETY_EDGE_INSET_WIDTH : height - (SAFETY_EDGE_INSET_WIDTH + SAFETY_EDGE_THICKNESS);
    g.rect(SAFETY_EDGE_INSET_WIDTH, edgeY, width - 2 * SAFETY_EDGE_INSET_WIDTH, SAFETY_EDGE_THICKNESS).fill(railColour.platformEdge);
    for (let x = FIRST_STRIPE_OFFSET_X; x < width - STRIPE_RIGHT_CLEARANCE; x += STRIPE_PITCH) {
      g.poly([
        x + STRIPE_SLANT_WIDTH, edgeY,
        x, edgeY + SAFETY_EDGE_THICKNESS,
        x + STRIPE_WIDTH, edgeY + SAFETY_EDGE_THICKNESS,
        x + (STRIPE_SLANT_WIDTH + STRIPE_WIDTH), edgeY,
      ]).fill({ color: STRIPE_COLOUR, alpha: STRIPE_OPACITY });
    }

    this.nameText.text = `${siloLayout.label.charAt(0).toUpperCase()}${siloLayout.label.slice(1)}`;
    this.nameText.position.set(NAME_OFFSET_X, siloLayout.trackAbove ? height + NAME_BOTTOM_DISTANCE_UNDER_SLAB : -NAME_GAP_ABOVE_SLAB);
    const textX = width / 2;
    const countY = height * (siloLayout.trackAbove ? COUNT_POSITION_SHARE_UNDER_TRACK : COUNT_POSITION_SHARE_ABOVE_TRACK);
    this.countText.position.set(textX, countY);
    this.captionText.position.set(textX, countY + COUNT_SIZE / 2);
    this.captionText.style.wordWrap = true;
    this.captionText.style.wordWrapWidth = width - WIDTH_BESIDE_CAPTION;
    this.departureText.text = launchLines(silo, "Departed")[0] ?? "";
    // Under the platform is the track: the last departure is written beside it.
    this.departureText.position.set(width + DEPARTURE_GAP_BESIDE_SLAB, siloLayout.trackAbove ? DEPARTURE_OFFSET_FROM_TOP : height - DEPARTURE_OFFSET_FROM_BOTTOM);

    this.outline
      .clear()
      .roundRect(-SELECTION_OUTLINE_GAP, -SELECTION_OUTLINE_GAP, width + 2 * SELECTION_OUTLINE_GAP, height + 2 * SELECTION_OUTLINE_GAP, OUTLINE_CORNER_RADIUS)
      .stroke({ width: SELECTION_OUTLINE_THICKNESS, color: selectionColour });
    this.hoverOutline
      .clear()
      .roundRect(-HOVER_OUTLINE_GAP, -HOVER_OUTLINE_GAP, width + 2 * HOVER_OUTLINE_GAP, height + 2 * HOVER_OUTLINE_GAP, OUTLINE_CORNER_RADIUS)
      .stroke({ width: HOVER_OUTLINE_THICKNESS, color: hoverColour, alpha: HOVER_OUTLINE_OPACITY });
    this.writeCount();
  }

  /** Shows what one feature released instead of the train's load; null shows the train again. */
  setFeatureCount(count: number | null): void {
    this.featureCount = count;
    this.writeCount();
  }

  /** How many work items of the load are assigned to the selected team member; null when none is selected, and the count is the whole load. */
  setMatched(matchedCount: number | null): void {
    this.matchedCount = matchedCount;
    this.writeCount();
  }

  private writeCount(): void {
    const { silo, released } = this.layout;
    let count = released;
    let caption = "released";
    if (this.featureCount !== null) {
      count = this.featureCount;
      caption = "released of this feature";
    } else if (silo.loading_rocket) {
      count = silo.loading_rocket.work_item_count;
      caption = rocketName(silo.loading_rocket);
    }
    if (this.matchedCount !== null && this.featureCount === null) {
      caption = `of ${count}, ${caption}`;
      count = this.matchedCount;
    }
    this.countText.text = String(count);
    this.countText.scale.set(1);
    const roomWidth = this.layout.rect.w * TILE - WIDTH_BESIDE_COUNT;
    if (this.countText.width > roomWidth) {
      this.countText.scale.set(roomWidth / this.countText.width);
    }
    this.captionText.text = caption;
  }

  setSelected(selected: boolean): void {
    this.outline.visible = selected;
  }

  setHovered(hovered: boolean): void {
    this.hoverOutline.visible = hovered;
  }
}
