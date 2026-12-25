// A line's rocket silo: a concrete pad with a pit, the rocket of the current iteration standing in it (an empty pit without one),
// the count of what it carries in large figures and the rocket's name below. The large silo of a line that ends also has its name
// above and its last launch under the pad; the small silo of a line that feeds another is the same drawing, scaled down.
import { Container, Graphics, type Text } from "pixi.js";
import { launchLines, rocketName } from "../../silo/rocketWords";
import { SILO_SIZE } from "../layout/floorMeasures";
import type { SiloLayout } from "../layout/line/lineLayout";
import { floorText } from "./floorText";
import { hoverColour, selectionColour, siloColour, textColour, TILE } from "./floorPalette";

/** The pad is drawn at the large silo's size, then scaled to the layout's. */
const SIDE = SILO_SIZE * TILE;

const SHADOW_OFFSET_X = 5;
const SHADOW_OFFSET_Y = 7;
const SHADOW_COLOUR = 0x000000;
const SHADOW_OPACITY = 0.45;

const PAD_CORNER_RADIUS = 8;
const PAD_TRIM_THICKNESS = 4;
const PAD_INNER_CORNER_RADIUS = 5;
const PAD_BOLT_INSET_WIDTH = 9;
const PAD_BOLT_RADIUS = 2.2;

const PIT_X = 8;
const PIT_WIDTH = 34;
const PIT_INSET_HEIGHT = 14;
const PIT_CORNER_RADIUS = 4;
const PIT_TRIM_THICKNESS = 3;
const PIT_TRIM_CORNER_RADIUS = 6;

const ROCKET_GAP_BELOW = 8;
const ROCKET_GAP_ABOVE = 10;
/** Both offsets are from the rocket's upright axis. */
const FIN_TIP_OFFSET_X = 13;
const FIN_ROOT_OFFSET_X = 6;
const FIN_HEIGHT = 22;
const BODY_WIDTH = 14;
const BODY_OFFSET_BELOW_TIP = 12;
const BODY_CORNER_RADIUS = 3;
const NOSE_HEIGHT = 14;
const BAND_OFFSET_ABOVE_BASE = 14;
const BAND_THICKNESS = 3;
const PORTHOLE_OFFSET_BELOW_TIP = 24;
const PORTHOLE_RADIUS = 3;
const BODY_SHADE_OFFSET_X = 3;
const BODY_SHADE_OFFSET_BELOW_TIP = 14;
const BODY_SHADE_WIDTH = 2;
const BODY_SHADE_GAP_ABOVE_BASE = 2;
const BODY_SHADE_COLOUR = 0x000000;
const BODY_SHADE_OPACITY = 0.18;

const NAME_FONT_SIZE = 16;
const NAME_OFFSET_X = 1;
const NAME_GAP_ABOVE_PAD = 4;

/** A text anchored here is centred on its position. */
const CENTRE_ANCHOR_SHARE = 0.5;
/** Moves the count and the caption right of the middle of the room beside the pit. */
const TEXT_OFFSET_X = 2;
const COUNT_SIZE = 36;
const COUNT_POSITION_SHARE = 0.46;
/** The room kept free beside the text, both sides together. */
const COUNT_SIDE_GAPS_WIDTH = 14;
const CAPTION_SIDE_GAPS_WIDTH = 12;
const CAPTION_FONT_SIZE = 11;

const LAUNCH_FONT_SIZE = 12;
const LAUNCH_OFFSET_X = 1;
const LAUNCH_GAP_BELOW_PAD = 10;

const SELECTION_OUTLINE = { gap: 7, cornerRadius: 12, thickness: 3 };
const HOVER_OUTLINE = { gap: 6, cornerRadius: 12, thickness: 2, opacity: 0.75 };

function capitalised(text: string): string {
  return text.charAt(0).toUpperCase() + text.slice(1);
}

export class RocketSilo extends Container {
  private readonly pad = new Graphics();
  private readonly nameText: Text;
  private readonly countText: Text;
  private matchedCount: number | null = null;
  private readonly captionText: Text;
  private readonly launchText: Text;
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
    this.launchText = floorText({ size: LAUNCH_FONT_SIZE, colour: textColour.muted });
    this.outline.visible = false;
    this.hoverOutline.visible = false;
    this.addChild(this.pad, this.nameText, this.countText, this.captionText, this.launchText, this.hoverOutline, this.outline);
    this.update(siloLayout);
  }

  update(siloLayout: SiloLayout): void {
    this.layout = siloLayout;
    const { rect, silo } = siloLayout;
    const width = SIDE;
    const height = SIDE;
    this.position.set(rect.x * TILE, rect.y * TILE);
    this.scale.set(rect.w / SILO_SIZE);
    this.nameText.visible = !siloLayout.small;
    this.launchText.visible = !siloLayout.small;

    const g = this.pad.clear();
    g.roundRect(SHADOW_OFFSET_X, SHADOW_OFFSET_Y, width, height, PAD_CORNER_RADIUS).fill({ color: SHADOW_COLOUR, alpha: SHADOW_OPACITY });
    g.roundRect(0, 0, width, height, PAD_CORNER_RADIUS).fill(siloColour.trim);
    g.roundRect(
      PAD_TRIM_THICKNESS,
      PAD_TRIM_THICKNESS,
      width - 2 * PAD_TRIM_THICKNESS,
      height - 2 * PAD_TRIM_THICKNESS,
      PAD_INNER_CORNER_RADIUS,
    ).fill(siloColour.pad);
    for (const [x, y] of [
      [PAD_BOLT_INSET_WIDTH, PAD_BOLT_INSET_WIDTH],
      [width - PAD_BOLT_INSET_WIDTH, PAD_BOLT_INSET_WIDTH],
      [PAD_BOLT_INSET_WIDTH, height - PAD_BOLT_INSET_WIDTH],
      [width - PAD_BOLT_INSET_WIDTH, height - PAD_BOLT_INSET_WIDTH],
    ] as const) {
      g.circle(x, y, PAD_BOLT_RADIUS).fill(siloColour.trim);
    }
    const pitTop = PIT_INSET_HEIGHT;
    const pitHeight = height - 2 * PIT_INSET_HEIGHT;
    g.roundRect(
      PIT_X - PIT_TRIM_THICKNESS,
      pitTop - PIT_TRIM_THICKNESS,
      PIT_WIDTH + 2 * PIT_TRIM_THICKNESS,
      pitHeight + 2 * PIT_TRIM_THICKNESS,
      PIT_TRIM_CORNER_RADIUS,
    ).fill(siloColour.trim);
    g.roundRect(PIT_X, pitTop, PIT_WIDTH, pitHeight, PIT_CORNER_RADIUS).fill(siloColour.pit);
    if (silo.loading_rocket) {
      const centre = PIT_X + PIT_WIDTH / 2;
      const baseY = pitTop + pitHeight - ROCKET_GAP_BELOW;
      const top = pitTop + ROCKET_GAP_ABOVE;
      g.poly([centre - FIN_TIP_OFFSET_X, baseY, centre - FIN_ROOT_OFFSET_X, baseY - FIN_HEIGHT, centre - FIN_ROOT_OFFSET_X, baseY]).fill(siloColour.fin);
      g.poly([centre + FIN_TIP_OFFSET_X, baseY, centre + FIN_ROOT_OFFSET_X, baseY - FIN_HEIGHT, centre + FIN_ROOT_OFFSET_X, baseY]).fill(siloColour.fin);
      g.roundRect(centre - BODY_WIDTH / 2, top + BODY_OFFSET_BELOW_TIP, BODY_WIDTH, baseY - top - BODY_OFFSET_BELOW_TIP, BODY_CORNER_RADIUS).fill(
        siloColour.rocket,
      );
      g.poly([centre - BODY_WIDTH / 2, top + NOSE_HEIGHT, centre, top, centre + BODY_WIDTH / 2, top + NOSE_HEIGHT]).fill(siloColour.fin);
      g.rect(centre - BODY_WIDTH / 2, baseY - BAND_OFFSET_ABOVE_BASE, BODY_WIDTH, BAND_THICKNESS).fill(siloColour.fin);
      g.circle(centre, top + PORTHOLE_OFFSET_BELOW_TIP, PORTHOLE_RADIUS).fill(siloColour.pit);
      g.rect(
        centre + BODY_SHADE_OFFSET_X,
        top + BODY_SHADE_OFFSET_BELOW_TIP,
        BODY_SHADE_WIDTH,
        baseY - top - BODY_SHADE_OFFSET_BELOW_TIP - BODY_SHADE_GAP_ABOVE_BASE,
      ).fill({ color: BODY_SHADE_COLOUR, alpha: BODY_SHADE_OPACITY });
    }

    this.nameText.text = capitalised(siloLayout.label);
    this.nameText.position.set(NAME_OFFSET_X, -NAME_GAP_ABOVE_PAD);
    const textX = (PIT_X + PIT_WIDTH + width) / 2 + TEXT_OFFSET_X;
    this.countText.position.set(textX, height * COUNT_POSITION_SHARE);
    this.captionText.position.set(textX, height * COUNT_POSITION_SHARE + COUNT_SIZE / 2);
    this.captionText.style.wordWrap = true;
    this.captionText.style.wordWrapWidth = width - PIT_X - PIT_WIDTH - CAPTION_SIDE_GAPS_WIDTH;
    this.launchText.text = launchLines(silo)[0] ?? "";
    this.launchText.position.set(LAUNCH_OFFSET_X, height + LAUNCH_GAP_BELOW_PAD);

    this.outline
      .clear()
      .roundRect(
        -SELECTION_OUTLINE.gap,
        -SELECTION_OUTLINE.gap,
        width + 2 * SELECTION_OUTLINE.gap,
        height + 2 * SELECTION_OUTLINE.gap,
        SELECTION_OUTLINE.cornerRadius,
      )
      .stroke({ width: SELECTION_OUTLINE.thickness, color: selectionColour });
    this.hoverOutline
      .clear()
      .roundRect(-HOVER_OUTLINE.gap, -HOVER_OUTLINE.gap, width + 2 * HOVER_OUTLINE.gap, height + 2 * HOVER_OUTLINE.gap, HOVER_OUTLINE.cornerRadius)
      .stroke({ width: HOVER_OUTLINE.thickness, color: hoverColour, alpha: HOVER_OUTLINE.opacity });
    this.writeCount();
  }

  /** Shows what one feature released instead of the rocket's load; null shows the rocket again. */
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
    const roomWidth = SIDE - PIT_X - PIT_WIDTH - COUNT_SIDE_GAPS_WIDTH;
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
