// A line's rocket silo: a concrete pad with a pit, the rocket of the current iteration standing in it (an empty pit without one),
// the count of what it carries in large figures and the rocket's name below. The large silo of a line that ends also has its name
// above and its last launch under the pad; the small silo of a line that feeds another is the same drawing, scaled down.
import { Container, Graphics, type Text } from "pixi.js";
import { launchLines, rocketName } from "../../silo/rocketWords";
import { SILO_SIZE } from "../layout/floorMeasures";
import type { SiloLayout } from "../layout/line/lineLayout";
import { floorText } from "./floorText";
import { hoverColour, selectionColour, siloColour, textColour, TILE } from "./floorPalette";

const PIT_X = 8;
const PIT_WIDTH = 34;
const COUNT_SIZE = 36;
/** The pad is drawn at the large silo's size, then scaled to the layout's. */
const SIDE = SILO_SIZE * TILE;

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
    this.nameText = floorText({ size: 16, colour: textColour.strong, weight: "600" });
    this.nameText.anchor.set(0, 1);
    this.countText = floorText({ size: COUNT_SIZE, colour: textColour.strong, weight: "700" });
    this.countText.anchor.set(0.5);
    this.captionText = floorText({ size: 11, colour: textColour.muted, weight: "600", align: "center" });
    this.captionText.anchor.set(0.5, 0);
    this.launchText = floorText({ size: 12, colour: textColour.muted });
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
    // Shadow, the pad with its trim and hazard corners, then the pit.
    g.roundRect(5, 7, width, height, 8).fill({ color: 0x000000, alpha: 0.45 });
    g.roundRect(0, 0, width, height, 8).fill(siloColour.trim);
    g.roundRect(4, 4, width - 8, height - 8, 5).fill(siloColour.pad);
    for (const [x, y] of [
      [9, 9],
      [width - 9, 9],
      [9, height - 9],
      [width - 9, height - 9],
    ] as const) {
      g.circle(x, y, 2.2).fill(siloColour.trim);
    }
    const pitTop = 14;
    const pitHeight = height - 28;
    g.roundRect(PIT_X - 3, pitTop - 3, PIT_WIDTH + 6, pitHeight + 6, 6).fill(siloColour.trim);
    g.roundRect(PIT_X, pitTop, PIT_WIDTH, pitHeight, 4).fill(siloColour.pit);
    if (silo.loading_rocket) {
      // The rocket standing in the pit: fins, body, a band, the nose and a porthole.
      const centre = PIT_X + PIT_WIDTH / 2;
      const baseY = pitTop + pitHeight - 8;
      const top = pitTop + 10;
      g.poly([centre - 13, baseY, centre - 6, baseY - 22, centre - 6, baseY]).fill(siloColour.fin);
      g.poly([centre + 13, baseY, centre + 6, baseY - 22, centre + 6, baseY]).fill(siloColour.fin);
      g.roundRect(centre - 7, top + 12, 14, baseY - top - 12, 3).fill(siloColour.rocket);
      g.poly([centre - 7, top + 14, centre, top, centre + 7, top + 14]).fill(siloColour.fin);
      g.rect(centre - 7, baseY - 14, 14, 3).fill(siloColour.fin);
      g.circle(centre, top + 24, 3).fill(siloColour.pit);
      g.rect(centre + 3, top + 14, 2, baseY - top - 16).fill({ color: 0x000000, alpha: 0.18 });
    }

    this.nameText.text = capitalised(siloLayout.label);
    this.nameText.position.set(1, -4);
    const textX = (PIT_X + PIT_WIDTH + width) / 2 + 2;
    this.countText.position.set(textX, height * 0.46);
    this.captionText.position.set(textX, height * 0.46 + COUNT_SIZE / 2);
    this.captionText.style.wordWrap = true;
    this.captionText.style.wordWrapWidth = width - PIT_X - PIT_WIDTH - 12;
    this.launchText.text = launchLines(silo)[0] ?? "";
    this.launchText.position.set(1, height + 10);

    this.outline.clear().roundRect(-7, -7, width + 14, height + 14, 12).stroke({ width: 3, color: selectionColour });
    this.hoverOutline.clear().roundRect(-6, -6, width + 12, height + 12, 12).stroke({ width: 2, color: hoverColour, alpha: 0.75 });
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
    const roomWidth = SIDE - PIT_X - PIT_WIDTH - 14;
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
