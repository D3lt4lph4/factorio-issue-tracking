// The floor under everything: bare ground, inside the factories dark steel plates with seams and corner bolts, a painted bay with dashed safety lines under each line's row,
// a painted bay under each column, and a frame around the columns of a group.
import { Container, Graphics, Rectangle, type Renderer, type Texture, TilingSprite } from "pixi.js";
import { FactoryFlow } from "../../api/servedList/FactoryFlow";
import type { GroupLayout } from "../layout/factory/columnFactoryLayout";
import { COLUMN_NAME_ROOM_HEIGHT, ROW_ABOVE, ROW_BELOW, SILO_SIZE } from "../layout/floorMeasures";
import type { FloorLayout } from "../layout/floorLayout";
import { floorColour, highlightColour, mailColour, maskColour, TILE } from "./floorPalette";
import type { SiloLayout } from "../layout/line/lineLayout";

const PLATE_COUNT_ACROSS_TEXTURE: number = 2;
const TEXTURE_PIXELS_PER_WORLD_PIXEL: number = 2;
/** Half of the seam between two plates. */
const PLATE_INSET_WIDTH: number = 1;
const PLATE_HIGHLIGHT_THICKNESS: number = 1;
const PLATE_HIGHLIGHT_OPACITY: number = 0.025;

interface Ridge {
  startX: number;
  startY: number;
  endX: number;
  endY: number;
}

/** A faint tread pattern: two short diagonal ridges per plate, from the plate's top left corner. */
const UPPER_LEFT_RIDGE: Ridge = { startX: 12, startY: 16, endX: 18, endY: 10 };
const LOWER_RIGHT_RIDGE: Ridge = { startX: 22, startY: 30, endX: 28, endY: 24 };
const RIDGE_THICKNESS: number = 1.4;
const RIDGE_OPACITY: number = 0.025;

const BOLT_INSET_WIDTH: number = 5;
const BOLT_RADIUS: number = 1.5;

/** In tiles. */
const GROUND_REACH_BEYOND_FLOOR: number = 40;

const BAY_CORNER_RADIUS: number = 8;
const BAY_OPACITY: number = 0.55;
const MAIL_BAY_OPACITY: number = 0.7;

/** The bay of a row, in tiles. */
const BAY_REACH_BEYOND_ROW_ENDS: number = 0.35;
const BAY_GAP_BELOW_ROW_TOP: number = 0.15;
const BAY_GAP_ABOVE_ROW_BOTTOM: number = 0.2;

/** The dashed lines inside the top and bottom edges of a row's bay. */
const SAFETY_LINE_GAP_AT_BAY_ENDS: number = 8;
const SAFETY_LINE_GAP_INSIDE_BAY_EDGE: number = 3;
const SAFETY_LINE_THICKNESS: number = 2;
const SAFETY_LINE_OPACITY: number = 0.35;
const DASH_LENGTH: number = 10;
/** From the start of one dash to the start of the next. */
const DASH_PITCH: number = 18;

/** The bay of a column, in tiles. */
const COLUMN_BAY_WIDTH: number = 5.5;
const COLUMN_BAY_REACH_LEFT_OF_AXIS: number = 2.25;
const COLUMN_BAY_GAP_INSIDE_NAME_ROOM: number = 0.15;
const COLUMN_BAY_REACH_ABOVE_PLATFORM: number = 0.05;
const COLUMN_BAY_REACH_BELOW_PLATFORM: number = 0.1;

const GROUP_FRAME_CORNER_RADIUS: number = 10;
const GROUP_FRAME_THICKNESS: number = 2;
const GROUP_FRAME_OPACITY: number = 0.55;

function drawPlateFace(plates: Graphics, { x, y, colour }: { x: number; y: number; colour: number }): void {
  plates.rect(x + PLATE_INSET_WIDTH, y + PLATE_INSET_WIDTH, TILE - 2 * PLATE_INSET_WIDTH, TILE - 2 * PLATE_INSET_WIDTH).fill(colour);
  plates
    .rect(x + PLATE_INSET_WIDTH, y + PLATE_INSET_WIDTH, TILE - 2 * PLATE_INSET_WIDTH, PLATE_HIGHLIGHT_THICKNESS)
    .fill({ color: highlightColour, alpha: PLATE_HIGHLIGHT_OPACITY });
}

function drawPlateRidges(plates: Graphics, { x, y }: { x: number; y: number }): void {
  plates
    .moveTo(x + UPPER_LEFT_RIDGE.startX, y + UPPER_LEFT_RIDGE.startY)
    .lineTo(x + UPPER_LEFT_RIDGE.endX, y + UPPER_LEFT_RIDGE.endY)
    .moveTo(x + LOWER_RIGHT_RIDGE.startX, y + LOWER_RIGHT_RIDGE.startY)
    .lineTo(x + LOWER_RIGHT_RIDGE.endX, y + LOWER_RIGHT_RIDGE.endY)
    .stroke({ width: RIDGE_THICKNESS, color: highlightColour, alpha: RIDGE_OPACITY });
}

function drawPlateBolts(plates: Graphics, { x, y }: { x: number; y: number }): void {
  for (const [dx, dy] of [
    [BOLT_INSET_WIDTH, BOLT_INSET_WIDTH],
    [TILE - BOLT_INSET_WIDTH, BOLT_INSET_WIDTH],
    [BOLT_INSET_WIDTH, TILE - BOLT_INSET_WIDTH],
    [TILE - BOLT_INSET_WIDTH, TILE - BOLT_INSET_WIDTH],
  ] as const) {
    plates.circle(x + dx, y + dy, BOLT_RADIUS).fill(floorColour.bolt);
  }
}

function plateTexture(renderer: Renderer): Texture {
  const size: number = TILE * PLATE_COUNT_ACROSS_TEXTURE;
  const plates: Graphics = new Graphics();
  plates.rect(0, 0, size, size).fill(floorColour.seam);
  for (let row: number = 0; row < PLATE_COUNT_ACROSS_TEXTURE; row += 1) {
    for (let column: number = 0; column < PLATE_COUNT_ACROSS_TEXTURE; column += 1) {
      const colour: number = (row + column) % 2 === 0 ? floorColour.tile : floorColour.tileAlternate;
      const x: number = column * TILE;
      const y: number = row * TILE;
      drawPlateFace(plates, { x, y, colour });
      drawPlateRidges(plates, { x, y });
      drawPlateBolts(plates, { x, y });
    }
  }
  const texture: Texture = renderer.generateTexture({ target: plates, frame: new Rectangle(0, 0, size, size), resolution: TEXTURE_PIXELS_PER_WORLD_PIXEL });
  plates.destroy();
  return texture;
}

/** The painted ground of each row, with a dashed safety line inside its top and bottom edges. */
function drawRowBays(g: Graphics, floorLayout: FloorLayout): void {
  for (const row of floorLayout.rows) {
    const hasSilo: boolean = floorLayout.silos.some((silo: SiloLayout): boolean => silo.lineKey === row.lineKey);
    const left: number = (row.startX - BAY_REACH_BEYOND_ROW_ENDS) * TILE;
    const right: number = (row.endX + (hasSilo ? SILO_SIZE : 0) + BAY_REACH_BEYOND_ROW_ENDS) * TILE;
    const top: number = (row.y - ROW_ABOVE + BAY_GAP_BELOW_ROW_TOP) * TILE;
    const bottom: number = (row.y + ROW_BELOW - BAY_GAP_ABOVE_ROW_BOTTOM) * TILE;
    g.roundRect(left, top, right - left, bottom - top, BAY_CORNER_RADIUS).fill(
      row.byEmail ? { color: mailColour.bay, alpha: MAIL_BAY_OPACITY } : { color: floorColour.bay, alpha: BAY_OPACITY },
    );
    dashedLine(g, { left: left + SAFETY_LINE_GAP_AT_BAY_ENDS, right: right - SAFETY_LINE_GAP_AT_BAY_ENDS, y: top + SAFETY_LINE_GAP_INSIDE_BAY_EDGE });
    dashedLine(g, { left: left + SAFETY_LINE_GAP_AT_BAY_ENDS, right: right - SAFETY_LINE_GAP_AT_BAY_ENDS, y: bottom - SAFETY_LINE_GAP_INSIDE_BAY_EDGE });
    g.stroke({ width: SAFETY_LINE_THICKNESS, color: floorColour.bayEdge, alpha: SAFETY_LINE_OPACITY });
  }
}

function drawColumnBays(g: Graphics, floorLayout: FloorLayout): void {
  for (const column of floorLayout.columns) {
    const left: number = (column.x - COLUMN_BAY_REACH_LEFT_OF_AXIS) * TILE;
    // The names are above a column that flows down, under one that flows up.
    const top: number =
      (column.flow === FactoryFlow.Down ? column.top - COLUMN_NAME_ROOM_HEIGHT + COLUMN_BAY_GAP_INSIDE_NAME_ROOM : column.top - COLUMN_BAY_REACH_ABOVE_PLATFORM) * TILE;
    const bottom: number =
      (column.flow === FactoryFlow.Down ? column.bottom + COLUMN_BAY_REACH_BELOW_PLATFORM : column.bottom + COLUMN_NAME_ROOM_HEIGHT - COLUMN_BAY_GAP_INSIDE_NAME_ROOM) * TILE;
    g.roundRect(left, top, COLUMN_BAY_WIDTH * TILE, bottom - top, BAY_CORNER_RADIUS).fill(
      column.byEmail ? { color: mailColour.bay, alpha: MAIL_BAY_OPACITY } : { color: floorColour.bay, alpha: BAY_OPACITY },
    );
  }
}

function drawGroupFrames(g: Graphics, floorLayout: FloorLayout): void {
  for (const group of floorLayout.groups) {
    const { rect }: GroupLayout = group;
    g.roundRect(rect.x * TILE, rect.y * TILE, rect.w * TILE, rect.h * TILE, GROUP_FRAME_CORNER_RADIUS).stroke({
      width: GROUP_FRAME_THICKNESS,
      color: floorColour.bayEdge,
      alpha: GROUP_FRAME_OPACITY,
    });
  }
}

function dashedLine(g: Graphics, { left, right, y }: { left: number; right: number; y: number }): void {
  for (let x: number = left; x < right; x += DASH_PITCH) {
    g.moveTo(x, y).lineTo(Math.min(x + DASH_LENGTH, right), y);
  }
}

export class FloorTiles extends Container {
  private readonly texture: Texture;
  private readonly ground: Graphics = new Graphics();
  private readonly plates: TilingSprite;
  /** The factories' rects: the plates show only there. */
  private readonly plated: Graphics = new Graphics();
  private readonly bays: Graphics = new Graphics();

  constructor(renderer: Renderer, floorLayout: FloorLayout) {
    super();
    this.texture = plateTexture(renderer);
    this.plates = new TilingSprite({ texture: this.texture, width: TILE, height: TILE });
    this.plates.mask = this.plated;
    this.addChild(this.ground, this.plates, this.plated, this.bays);
    this.update(floorLayout);
  }

  update(floorLayout: FloorLayout): void {
    this.drawGround(floorLayout);
    this.layPlates(floorLayout);
    const g: Graphics = this.bays.clear();
    drawRowBays(g, floorLayout);
    drawColumnBays(g, floorLayout);
    drawGroupFrames(g, floorLayout);
  }

  private drawGround({ bounds }: FloorLayout): void {
    this.ground
      .clear()
      .rect(
        (bounds.x - GROUND_REACH_BEYOND_FLOOR) * TILE,
        (bounds.y - GROUND_REACH_BEYOND_FLOOR) * TILE,
        (bounds.w + 2 * GROUND_REACH_BEYOND_FLOOR) * TILE,
        (bounds.h + 2 * GROUND_REACH_BEYOND_FLOOR) * TILE,
      )
      .fill(floorColour.ground);
  }

  private layPlates({ width, height, factories }: FloorLayout): void {
    this.plates.width = width * TILE;
    this.plates.height = height * TILE;
    this.plates.visible = factories.length > 0;
    this.plated.clear();
    for (const { rect } of factories) {
      this.plated.rect(rect.x * TILE, rect.y * TILE, rect.w * TILE, rect.h * TILE).fill(maskColour);
    }
  }

  override destroy(): void {
    super.destroy({ children: true });
    this.texture.destroy(true);
  }
}
