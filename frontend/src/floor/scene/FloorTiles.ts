// The floor under everything: bare ground, inside the factories dark steel plates with seams and corner bolts, a painted bay with dashed safety lines under each line's row,
// a painted bay under each column, and a frame around the columns of a group.
import { Container, Graphics, Rectangle, type Renderer, type Texture, TilingSprite } from "pixi.js";
import { COLUMN_NAME_ROOM, ROW_ABOVE, ROW_BELOW, SILO_SIZE } from "../layout/floorMeasures";
import type { FloorLayout } from "../layout/floorLayout";
import { floorColour, mailColour, TILE } from "./floorPalette";

function plateTexture(renderer: Renderer): Texture {
  const size = TILE * 2;
  const plates = new Graphics();
  plates.rect(0, 0, size, size).fill(floorColour.seam);
  for (let row = 0; row < 2; row += 1) {
    for (let column = 0; column < 2; column += 1) {
      const colour = (row + column) % 2 === 0 ? floorColour.tile : floorColour.tileAlternate;
      const x = column * TILE;
      const y = row * TILE;
      plates.rect(x + 1, y + 1, TILE - 2, TILE - 2).fill(colour);
      plates.rect(x + 1, y + 1, TILE - 2, 1).fill({ color: 0xffffff, alpha: 0.025 });
      // A faint tread pattern: two short diagonal ridges per plate.
      plates.moveTo(x + 12, y + 16).lineTo(x + 18, y + 10).moveTo(x + 22, y + 30).lineTo(x + 28, y + 24).stroke({ width: 1.4, color: 0xffffff, alpha: 0.025 });
      for (const [dx, dy] of [
        [5, 5],
        [TILE - 5, 5],
        [5, TILE - 5],
        [TILE - 5, TILE - 5],
      ] as const) {
        plates.circle(x + dx, y + dy, 1.5).fill(floorColour.bolt);
      }
    }
  }
  const texture = renderer.generateTexture({ target: plates, frame: new Rectangle(0, 0, size, size), resolution: 2 });
  plates.destroy();
  return texture;
}

function dashedLine(g: Graphics, x1: number, y: number, x2: number): void {
  for (let x = x1; x < x2; x += 18) {
    g.moveTo(x, y).lineTo(Math.min(x + 10, x2), y);
  }
}

export class FloorTiles extends Container {
  private readonly texture: Texture;
  private readonly ground = new Graphics();
  private readonly plates: TilingSprite;
  /** The factories' rects: the plates show only there. */
  private readonly plated = new Graphics();
  private readonly bays = new Graphics();

  constructor(renderer: Renderer, layout: FloorLayout) {
    super();
    this.texture = plateTexture(renderer);
    this.plates = new TilingSprite({ texture: this.texture, width: TILE, height: TILE });
    this.plates.mask = this.plated;
    this.addChild(this.ground, this.plates, this.plated, this.bays);
    this.update(layout);
  }

  update(layout: FloorLayout): void {
    const { width, height, bounds } = layout;
    this.ground
      .clear()
      .rect((bounds.x - 40) * TILE, (bounds.y - 40) * TILE, (bounds.w + 80) * TILE, (bounds.h + 80) * TILE)
      .fill(floorColour.ground);
    this.plates.width = width * TILE;
    this.plates.height = height * TILE;
    this.plates.visible = layout.factories.length > 0;
    this.plated.clear();
    for (const { rect } of layout.factories) {
      this.plated.rect(rect.x * TILE, rect.y * TILE, rect.w * TILE, rect.h * TILE).fill(0xffffff);
    }
    const g = this.bays.clear();
    for (const row of layout.rows) {
      const hasSilo = layout.silos.some((silo) => silo.lineKey === row.lineKey);
      const left = (row.startX - 0.35) * TILE;
      const right = (row.endX + (hasSilo ? SILO_SIZE : 0) + 0.35) * TILE;
      const top = (row.y - ROW_ABOVE + 0.15) * TILE;
      const bottom = (row.y + ROW_BELOW - 0.2) * TILE;
      g.roundRect(left, top, right - left, bottom - top, 8).fill(
        row.byEmail ? { color: mailColour.bay, alpha: 0.7 } : { color: floorColour.bay, alpha: 0.55 },
      );
      dashedLine(g, left + 8, top + 3, right - 8);
      dashedLine(g, left + 8, bottom - 3, right - 8);
      g.stroke({ width: 2, color: floorColour.bayEdge, alpha: 0.35 });
    }
    for (const column of layout.columns) {
      const left = (column.x - 2.25) * TILE;
      // The names are above a column that flows down, under one that flows up.
      const top = (column.flow === "down" ? column.top - COLUMN_NAME_ROOM + 0.15 : column.top - 0.05) * TILE;
      const bottom = (column.flow === "down" ? column.bottom + 0.1 : column.bottom + COLUMN_NAME_ROOM - 0.15) * TILE;
      g.roundRect(left, top, 5.5 * TILE, bottom - top, 8).fill(
        column.byEmail ? { color: mailColour.bay, alpha: 0.7 } : { color: floorColour.bay, alpha: 0.55 },
      );
    }
    for (const group of layout.groups) {
      const { rect } = group;
      g.roundRect(rect.x * TILE, rect.y * TILE, rect.w * TILE, rect.h * TILE, 10).stroke({ width: 2, color: floorColour.bayEdge, alpha: 0.55 });
    }
  }

  override destroy(): void {
    super.destroy({ children: true });
    this.texture.destroy(true);
  }
}
