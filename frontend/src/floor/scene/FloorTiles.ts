// The floor under everything: dark steel plates with seams and corner bolts, repeated over the whole floor.
import { Container, Graphics, Rectangle, type Renderer, type Texture, TilingSprite } from "pixi.js";
import { floorColour, TILE } from "./floorPalette";

function plateTexture(renderer: Renderer): Texture {
  const size = TILE * 2;
  const plates = new Graphics();
  plates.rect(0, 0, size, size).fill(floorColour.seam);
  for (let row = 0; row < 2; row += 1) {
    for (let column = 0; column < 2; column += 1) {
      const colour = (row + column) % 2 === 0 ? floorColour.tile : floorColour.tileAlternate;
      plates.rect(column * TILE + 1, row * TILE + 1, TILE - 2, TILE - 2).fill(colour);
      for (const [dx, dy] of [
        [5, 5],
        [TILE - 5, 5],
        [5, TILE - 5],
        [TILE - 5, TILE - 5],
      ] as const) {
        plates.circle(column * TILE + dx, row * TILE + dy, 1.5).fill(floorColour.bolt);
      }
    }
  }
  const texture = renderer.generateTexture({ target: plates, frame: new Rectangle(0, 0, size, size), resolution: 2 });
  plates.destroy();
  return texture;
}

export class FloorTiles extends Container {
  private readonly texture: Texture;

  /** `width` and `height` in tiles. */
  constructor(renderer: Renderer, width: number, height: number) {
    super();
    this.texture = plateTexture(renderer);
    const ground = new Graphics().rect(-TILE * 40, -TILE * 40, (width + 80) * TILE, (height + 80) * TILE).fill(floorColour.ground);
    const plates = new TilingSprite({ texture: this.texture, width: width * TILE, height: height * TILE });
    this.addChild(ground, plates);
  }

  override destroy(): void {
    super.destroy({ children: true });
    this.texture.destroy(true);
  }
}
