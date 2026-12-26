// A work item: a small bevelled crate coloured by how long it has been in its step, with a warning mark when it carries warnings.
// Drawn from textures made once per scene, so hundreds of items stay cheap; it can be dimmed, highlighted, and reused for another item after a reload.
import { Container, Graphics, Rectangle, type Renderer, Sprite, type Texture } from "pixi.js";
import { AgeTone } from "../../api/servedList/AgeTone";
import { WORK_ITEM_SIZE } from "../layout/floorMeasures";
import type { WorkItemLayout } from "../layout/line/lineLayout";
import { CENTRE_ANCHOR_SHARE } from "./centreAnchor";
import { highlightColour, workItemColour, selectionColour, shadeColour, shadowColour, TILE, toneColour } from "./floorPalette";
import { mixedColour } from "./mixedColour";

const DIMMED_ALPHA: number = 0.18;
const SIZE: number = WORK_ITEM_SIZE * TILE;
const CRATE_TEXTURE_PADDING: number = 5;
const TEXTURE_PIXELS_PER_WORLD_PIXEL: number = 4;

const SHADOW_OPACITY: number = 0.5;
const SHADOW_OFFSET_X: number = 1.2;
const SHADOW_OFFSET_Y: number = 2;

const CRATE_CORNER_RADIUS: number = 3;

const LID_INSET_WIDTH: number = 1.3;
const LID_CORNER_RADIUS: number = 2;

/** The lid's bevel: lit top and left, shaded bottom and right. Each share is how far the lid's colour goes towards the light or the shade. */
const BEVEL_THICKNESS: number = 1.6;
/** From the crate's right or bottom side to the start of the shaded bevel along it: the lid's inset and the bevel's thickness. */
const SHADED_BEVEL_INSET_WIDTH: number = 2.9;
const TOP_BEVEL_LIGHT_SHARE: number = 0.45;
const LEFT_BEVEL_LIGHT_SHARE: number = 0.3;
const BOTTOM_BEVEL_SHADE_SHARE: number = 0.35;
const RIGHT_BEVEL_SHADE_SHARE: number = 0.25;

const LID_SEAM_INSET_WIDTH: number = 3;
const LID_SEAM_THICKNESS: number = 1.2;
const LID_SEAM_SHADE_SHARE: number = 0.4;

const NAIL_INSET_WIDTH: number = 3.4;
const NAIL_RADIUS: number = 0.8;
const NAIL_SHADE_SHARE: number = 0.5;

/** The warning mark is drawn around its own centre, at 0, 0. */
const WARNING_TRIANGLE_TOP_Y: number = -5.5;
const WARNING_TRIANGLE_BOTTOM_Y: number = 4.2;
const WARNING_TRIANGLE_HALF_WIDTH: number = 5.5;
const WARNING_TRIANGLE_EDGE_THICKNESS: number = 1.2;
const EXCLAMATION_MARK_WIDTH: number = 1.4;
const EXCLAMATION_BAR_TOP_Y: number = -2.4;
const EXCLAMATION_BAR_HEIGHT: number = 3.6;
const EXCLAMATION_DOT_TOP_Y: number = 2;
const EXCLAMATION_DOT_HEIGHT: number = 1.3;
const WARNING_TEXTURE_SIZE: number = 14;
/** From the crate's top right corner to the centre of the warning mark. */
const WARNING_INSET_WIDTH: number = 1;

const RING_GAP_AROUND_CRATE: number = 4;
const RING_CORNER_RADIUS: number = 5;
const RING_THICKNESS: number = 2.5;
const RING_TEXTURE_PADDING: number = 7;

export interface WorkItemTextures {
  crate: Record<AgeTone, Texture>;
  warning: Texture;
  ring: Texture;
}

function render(renderer: Renderer, g: Graphics, size: number): Texture {
  const texture: Texture = renderer.generateTexture({ target: g, frame: new Rectangle(-size / 2, -size / 2, size, size), resolution: TEXTURE_PIXELS_PER_WORLD_PIXEL });
  g.destroy();
  return texture;
}

function drawCrateBox(g: Graphics, colour: number): void {
  const halfSize: number = SIZE / 2;
  g.roundRect(-halfSize + SHADOW_OFFSET_X, -halfSize + SHADOW_OFFSET_Y, SIZE, SIZE, CRATE_CORNER_RADIUS).fill({ color: shadowColour, alpha: SHADOW_OPACITY });
  g.roundRect(-halfSize, -halfSize, SIZE, SIZE, CRATE_CORNER_RADIUS).fill(workItemColour.edge);
  g.roundRect(-halfSize + LID_INSET_WIDTH, -halfSize + LID_INSET_WIDTH, SIZE - 2 * LID_INSET_WIDTH, SIZE - 2 * LID_INSET_WIDTH, LID_CORNER_RADIUS).fill(colour);
}

/** The lid's edges: lit at the top and the left, shaded at the bottom and the right. */
function drawLidBevels(g: Graphics, colour: number): void {
  const halfSize: number = SIZE / 2;
  g.rect(-halfSize + LID_INSET_WIDTH, -halfSize + LID_INSET_WIDTH, SIZE - 2 * LID_INSET_WIDTH, BEVEL_THICKNESS)
    .fill(mixedColour(colour, { towardsColour: highlightColour, share: TOP_BEVEL_LIGHT_SHARE }));
  g.rect(-halfSize + LID_INSET_WIDTH, -halfSize + LID_INSET_WIDTH, BEVEL_THICKNESS, SIZE - 2 * LID_INSET_WIDTH)
    .fill(mixedColour(colour, { towardsColour: highlightColour, share: LEFT_BEVEL_LIGHT_SHARE }));
  g.rect(-halfSize + LID_INSET_WIDTH, halfSize - SHADED_BEVEL_INSET_WIDTH, SIZE - 2 * LID_INSET_WIDTH, BEVEL_THICKNESS)
    .fill(mixedColour(colour, { towardsColour: shadeColour, share: BOTTOM_BEVEL_SHADE_SHARE }));
  g.rect(halfSize - SHADED_BEVEL_INSET_WIDTH, -halfSize + LID_INSET_WIDTH, BEVEL_THICKNESS, SIZE - 2 * LID_INSET_WIDTH)
    .fill(mixedColour(colour, { towardsColour: shadeColour, share: RIGHT_BEVEL_SHADE_SHARE }));
}

function drawLidSeam(g: Graphics, colour: number): void {
  g.rect(-SIZE / 2 + LID_SEAM_INSET_WIDTH, -LID_SEAM_THICKNESS / 2, SIZE - 2 * LID_SEAM_INSET_WIDTH, LID_SEAM_THICKNESS)
    .fill(mixedColour(colour, { towardsColour: shadeColour, share: LID_SEAM_SHADE_SHARE }));
}

function drawNails(g: Graphics, colour: number): void {
  const halfSize: number = SIZE / 2;
  for (const [x, y] of [
    [-halfSize + NAIL_INSET_WIDTH, -halfSize + NAIL_INSET_WIDTH],
    [halfSize - NAIL_INSET_WIDTH, -halfSize + NAIL_INSET_WIDTH],
    [-halfSize + NAIL_INSET_WIDTH, halfSize - NAIL_INSET_WIDTH],
    [halfSize - NAIL_INSET_WIDTH, halfSize - NAIL_INSET_WIDTH],
  ] as const) {
    g.circle(x, y, NAIL_RADIUS).fill(mixedColour(colour, { towardsColour: shadeColour, share: NAIL_SHADE_SHARE }));
  }
}

function crateTexture(renderer: Renderer, ageTone: AgeTone): Texture {
  const colour: number = toneColour[ageTone];
  const g: Graphics = new Graphics();
  drawCrateBox(g, colour);
  drawLidBevels(g, colour);
  drawLidSeam(g, colour);
  drawNails(g, colour);
  return render(renderer, g, SIZE + 2 * CRATE_TEXTURE_PADDING);
}

/** A triangle with an exclamation mark, for an item with a warning. */
function warningTexture(renderer: Renderer): Texture {
  const warning: Graphics = new Graphics();
  warning
    .poly([0, WARNING_TRIANGLE_TOP_Y, WARNING_TRIANGLE_HALF_WIDTH, WARNING_TRIANGLE_BOTTOM_Y, -WARNING_TRIANGLE_HALF_WIDTH, WARNING_TRIANGLE_BOTTOM_Y])
    .fill(workItemColour.warning)
    .stroke({ width: WARNING_TRIANGLE_EDGE_THICKNESS, color: workItemColour.warningEdge, join: "round" });
  warning.rect(-EXCLAMATION_MARK_WIDTH / 2, EXCLAMATION_BAR_TOP_Y, EXCLAMATION_MARK_WIDTH, EXCLAMATION_BAR_HEIGHT).fill(workItemColour.warningEdge);
  warning.rect(-EXCLAMATION_MARK_WIDTH / 2, EXCLAMATION_DOT_TOP_Y, EXCLAMATION_MARK_WIDTH, EXCLAMATION_DOT_HEIGHT).fill(workItemColour.warningEdge);
  return render(renderer, warning, WARNING_TEXTURE_SIZE);
}

/** The ring around a selected item. */
function ringTexture(renderer: Renderer): Texture {
  const halfSize: number = SIZE / 2;
  const ringSize: number = SIZE + 2 * RING_GAP_AROUND_CRATE;
  const ring: Graphics = new Graphics()
    .roundRect(-halfSize - RING_GAP_AROUND_CRATE, -halfSize - RING_GAP_AROUND_CRATE, ringSize, ringSize, RING_CORNER_RADIUS)
    .stroke({ width: RING_THICKNESS, color: selectionColour });
  return render(renderer, ring, SIZE + 2 * RING_TEXTURE_PADDING);
}

export function createWorkItemTextures(renderer: Renderer): WorkItemTextures {
  return {
    crate: { [AgeTone.Within]: crateTexture(renderer, AgeTone.Within), [AgeTone.UpToTwice]: crateTexture(renderer, AgeTone.UpToTwice), [AgeTone.Beyond]: crateTexture(renderer, AgeTone.Beyond) },
    warning: warningTexture(renderer),
    ring: ringTexture(renderer),
  };
}

export function destroyWorkItemTextures(workItemTextures: WorkItemTextures): void {
  for (const texture of [...Object.values(workItemTextures.crate), workItemTextures.warning, workItemTextures.ring]) {
    texture.destroy(true);
  }
}

export class WorkItem extends Container {
  private readonly crate: Sprite;
  private readonly warning: Sprite;
  private readonly ring: Sprite;
  workItemLayout!: WorkItemLayout;

  constructor(workItemLayout: WorkItemLayout, private readonly workItemTextures: WorkItemTextures) {
    super();
    this.crate = new Sprite({ texture: workItemTextures.crate[AgeTone.Within], anchor: CENTRE_ANCHOR_SHARE });
    this.warning = new Sprite({ texture: workItemTextures.warning, anchor: CENTRE_ANCHOR_SHARE });
    this.warning.position.set(SIZE / 2 - WARNING_INSET_WIDTH, -SIZE / 2 + WARNING_INSET_WIDTH);
    this.ring = new Sprite({ texture: workItemTextures.ring, anchor: CENTRE_ANCHOR_SHARE });
    this.ring.visible = false;
    this.addChild(this.crate, this.warning, this.ring);
    this.update(workItemLayout);
  }

  /** Takes on the work item and its spot; does not move the crate (the scene places or sends it). */
  update(workItemLayout: WorkItemLayout): void {
    this.workItemLayout = workItemLayout;
    this.crate.texture = this.workItemTextures.crate[workItemLayout.workItem.age_tone];
    this.warning.visible = workItemLayout.workItem.work_item_warnings.length > 0;
    this.scale.set(1);
    this.visible = true;
  }

  /** Puts the crate on its spot. */
  place(): void {
    this.position.set(this.workItemLayout.centre.x * TILE, this.workItemLayout.centre.y * TILE);
  }

  setDimmed(dimmed: boolean): void {
    this.alpha = dimmed ? DIMMED_ALPHA : 1;
  }

  setHighlighted(highlighted: boolean): void {
    this.ring.visible = highlighted;
  }
}
