// A line's rocket silo: a concrete pad with a pit, the rocket of the current iteration standing in it (an empty pit without one),
// the count of what it carries in large figures and the rocket's name below. The large silo of a line that ends also has its name
// above and its last launch under the pad, or, on a column, where they keep off the track; the small silo
// of a line that feeds another is the same drawing, scaled down.
import { Container, Graphics, type Text } from "pixi.js";
import { launchLines, rocketName } from "../../silo/rocketWords";
import { SILO_SIZE } from "../layout/floorMeasures";
import type { ColumnLayout, SiloLayout } from "../layout/line/lineLayout";
import { capitalised } from "./capitalised";
import { castTallShadow } from "./castShadow";
import { shadeColour, siloColour, TILE } from "./floorPalette";
import { GAP_UNDER_NAME, NAME_OFFSET_X, nameText } from "./nameText";
import { outlineBox } from "./outlines";
import { shrinkToWidth } from "./shrinkToWidth";
import { lastLaunchText, writeTextsOnColumn, SILO_COUNT_FONT_SIZE, siloCaptionText, siloCountText } from "./siloTexts";

/** The pad is drawn at the large silo's size, then scaled to the layout's. */
const SIDE: number = SILO_SIZE * TILE;

const PAD_CORNER_RADIUS: number = 8;
const PAD_TRIM_THICKNESS: number = 4;
const PAD_INNER_CORNER_RADIUS: number = 5;
const PAD_BOLT_INSET_WIDTH: number = 9;
const PAD_BOLT_RADIUS: number = 2.2;

const PIT_X: number = 8;
const PIT_WIDTH: number = 34;
const PIT_INSET_HEIGHT: number = 14;
const PIT_CORNER_RADIUS: number = 4;
const PIT_TRIM_THICKNESS: number = 3;
const PIT_TRIM_CORNER_RADIUS: number = 6;

const ROCKET_GAP_BELOW: number = 8;
const ROCKET_GAP_ABOVE: number = 10;
/** Both offsets are from the rocket's upright axis. */
const FIN_TIP_OFFSET_X: number = 13;
const FIN_ROOT_OFFSET_X: number = 6;
const FIN_HEIGHT: number = 22;
const BODY_WIDTH: number = 14;
const BODY_OFFSET_BELOW_TIP: number = 12;
const BODY_CORNER_RADIUS: number = 3;
const NOSE_HEIGHT: number = 14;
const BAND_OFFSET_ABOVE_BASE: number = 14;
const BAND_THICKNESS: number = 3;
const PORTHOLE_OFFSET_BELOW_TIP: number = 24;
const PORTHOLE_RADIUS: number = 3;
const BODY_SHADE_OFFSET_X: number = 3;
const BODY_SHADE_OFFSET_BELOW_TIP: number = 14;
const BODY_SHADE_WIDTH: number = 2;
const BODY_SHADE_GAP_ABOVE_BASE: number = 2;
const BODY_SHADE_OPACITY: number = 0.18;

/** Moves the count and the caption right of the middle of the room beside the pit. */
const TEXT_OFFSET_X: number = 2;
const COUNT_POSITION_SHARE: number = 0.46;
/** The room kept free beside the text, both sides together. */
const COUNT_SIDE_GAPS_WIDTH: number = 14;
const CAPTION_SIDE_GAPS_WIDTH: number = 12;

const LAUNCH_OFFSET_X: number = 1;
const LAUNCH_GAP_BELOW_PAD: number = 10;

const OUTLINE_CORNER_RADIUS: number = 12;

export class RocketSilo extends Container {
  private readonly pad: Graphics = new Graphics();
  private readonly nameText: Text;
  private readonly countText: Text;
  private matchedCount: number | null = null;
  private readonly captionText: Text;
  private readonly launchText: Text;
  private readonly outline: Graphics = new Graphics();
  private readonly hoverOutline: Graphics = new Graphics();
  private featureCount: number | null = null;
  layout!: SiloLayout;

  constructor(siloLayout: SiloLayout, columnLayout: ColumnLayout | null) {
    super();
    this.nameText = nameText();
    this.countText = siloCountText();
    this.captionText = siloCaptionText();
    this.launchText = lastLaunchText();
    this.outline.visible = false;
    this.hoverOutline.visible = false;
    this.addChild(this.pad, this.nameText, this.countText, this.captionText, this.launchText, this.hoverOutline, this.outline);
    this.update(siloLayout, columnLayout);
  }

  /** `columnLayout` is that of the line of the silo; null when the line is a row. */
  update(siloLayout: SiloLayout, columnLayout: ColumnLayout | null): void {
    this.layout = siloLayout;
    const { rect, silo }: SiloLayout = siloLayout;
    const width: number = SIDE;
    const height: number = SIDE;
    this.position.set(rect.x * TILE, rect.y * TILE);
    this.scale.set(rect.w / SILO_SIZE);
    this.nameText.visible = !siloLayout.small;
    this.launchText.visible = !siloLayout.small;

    const g: Graphics = this.pad.clear();
    castTallShadow(g, { width, height, cornerRadius: PAD_CORNER_RADIUS });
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
    const pitTop: number = PIT_INSET_HEIGHT;
    const pitHeight: number = height - 2 * PIT_INSET_HEIGHT;
    g.roundRect(
      PIT_X - PIT_TRIM_THICKNESS,
      pitTop - PIT_TRIM_THICKNESS,
      PIT_WIDTH + 2 * PIT_TRIM_THICKNESS,
      pitHeight + 2 * PIT_TRIM_THICKNESS,
      PIT_TRIM_CORNER_RADIUS,
    ).fill(siloColour.trim);
    g.roundRect(PIT_X, pitTop, PIT_WIDTH, pitHeight, PIT_CORNER_RADIUS).fill(siloColour.pit);
    if (silo.loading_rocket) {
      const centre: number = PIT_X + PIT_WIDTH / 2;
      const baseY: number = pitTop + pitHeight - ROCKET_GAP_BELOW;
      const top: number = pitTop + ROCKET_GAP_ABOVE;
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
      ).fill({ color: shadeColour, alpha: BODY_SHADE_OPACITY });
    }

    const textX: number = (PIT_X + PIT_WIDTH + width) / 2 + TEXT_OFFSET_X;
    this.countText.position.set(textX, height * COUNT_POSITION_SHARE);
    this.captionText.position.set(textX, height * COUNT_POSITION_SHARE + SILO_COUNT_FONT_SIZE / 2);
    this.captionText.style.wordWrap = true;
    this.captionText.style.wordWrapWidth = width - PIT_X - PIT_WIDTH - CAPTION_SIDE_GAPS_WIDTH;
    if (columnLayout === null) {
      this.writeTextsOnRow();
    } else {
      writeTextsOnColumn({ nameText: this.nameText, lastLaunchText: this.launchText, siloLayout, columnLayout });
    }

    outlineBox({ selectionOutline: this.outline, hoverOutline: this.hoverOutline }, { width, height, cornerRadius: OUTLINE_CORNER_RADIUS });
    this.writeCount();
  }

  /** The name and the last launch at their places on a row. */
  private writeTextsOnRow(): void {
    this.nameText.text = capitalised(this.layout.label);
    this.nameText.scale.set(1);
    this.nameText.position.set(NAME_OFFSET_X, -GAP_UNDER_NAME);
    this.launchText.text = launchLines(this.layout.silo)[0] ?? "";
    this.launchText.style.wordWrap = false;
    this.launchText.scale.set(1);
    this.launchText.anchor.set(0, 0);
    this.launchText.position.set(LAUNCH_OFFSET_X, SIDE + LAUNCH_GAP_BELOW_PAD);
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
    const { silo, released }: SiloLayout = this.layout;
    let count: number = released;
    let caption: string = "released";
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
    shrinkToWidth(this.countText, SIDE - PIT_X - PIT_WIDTH - COUNT_SIDE_GAPS_WIDTH);
    this.captionText.text = caption;
  }

  setSelected(selected: boolean): void {
    this.outline.visible = selected;
  }

  setHovered(hovered: boolean): void {
    this.hoverOutline.visible = hovered;
  }
}
