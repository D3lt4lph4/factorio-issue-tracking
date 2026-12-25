// The end of a line that ships by train: a concrete platform with a yellow safety edge along its track (under it, or above it
// for a column that flows up), the count of what
// the current iteration's train carries in large figures and its name below, the line's end state above and its last departure under.
import { Container, Graphics, type Text } from "pixi.js";
import { launchLines, rocketName } from "../../silo/rocketWords";
import type { SiloLayout } from "../layout/line/lineLayout";
import { floorText } from "./floorText";
import { hoverColour, railColour, selectionColour, textColour, TILE } from "./floorPalette";

const COUNT_SIZE = 36;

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
    this.nameText = floorText({ size: 16, colour: textColour.strong, weight: "600" });
    this.nameText.anchor.set(0, 1);
    this.countText = floorText({ size: COUNT_SIZE, colour: textColour.strong, weight: "700" });
    this.countText.anchor.set(0.5);
    this.captionText = floorText({ size: 11, colour: textColour.muted, weight: "600", align: "center" });
    this.captionText.anchor.set(0.5, 0);
    this.departureText = floorText({ size: 12, colour: textColour.muted });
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
    // Shadow, the slab with its paving joints, then the safety edge along the track.
    g.roundRect(5, 7, width, height, 6).fill({ color: 0x000000, alpha: 0.45 });
    g.roundRect(0, 0, width, height, 6).fill(railColour.platform);
    for (let y = 30; y < height - 14; y += 30) {
      g.rect(4, y, width - 8, 1).fill({ color: 0x000000, alpha: 0.18 });
    }
    const edgeY = siloLayout.trackAbove ? 3 : height - 12;
    g.rect(3, edgeY, width - 6, 9).fill(railColour.platformEdge);
    for (let x = 6; x < width - 10; x += 14) {
      g.poly([x + 7, edgeY, x, edgeY + 9, x + 5, edgeY + 9, x + 12, edgeY]).fill({ color: 0x1a1a1a, alpha: 0.75 });
    }

    this.nameText.text = `${siloLayout.label.charAt(0).toUpperCase()}${siloLayout.label.slice(1)}`;
    this.nameText.position.set(1, siloLayout.trackAbove ? height + 20 : -4);
    const textX = width / 2;
    const countY = height * (siloLayout.trackAbove ? 0.5 : 0.36);
    this.countText.position.set(textX, countY);
    this.captionText.position.set(textX, countY + COUNT_SIZE / 2);
    this.captionText.style.wordWrap = true;
    this.captionText.style.wordWrapWidth = width - 14;
    this.departureText.text = launchLines(silo, "Departed")[0] ?? "";
    // Under the platform is the track: the last departure is written beside it.
    this.departureText.position.set(width + 8, siloLayout.trackAbove ? 4 : height - 18);

    this.outline.clear().roundRect(-7, -7, width + 14, height + 14, 10).stroke({ width: 3, color: selectionColour });
    this.hoverOutline.clear().roundRect(-6, -6, width + 12, height + 12, 10).stroke({ width: 2, color: hoverColour, alpha: 0.75 });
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
    const roomWidth = this.layout.rect.w * TILE - 16;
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
