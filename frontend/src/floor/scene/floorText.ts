// How text is drawn on the floor: one font, rendered sharp enough to stay readable when zoomed in.
import { Text, type TextStyleAlign, type TextStyleFontWeight } from "pixi.js";
import { FONT_FAMILY } from "./floorPalette";

/** Text is drawn this much finer than the floor, to stay sharp when zoomed in. */
const TEXTURE_PIXELS_PER_WORLD_PIXEL: number = 3;
const LINE_HEIGHT_RATIO: number = 1.2;

export interface FloorTextStyle {
  size: number;
  colour: number;
  weight?: TextStyleFontWeight;
  wrapWidth?: number;
  align?: TextStyleAlign;
  letterSpacing?: number;
}

export function floorText(floorTextStyle: FloorTextStyle): Text {
  return new Text({
    resolution: TEXTURE_PIXELS_PER_WORLD_PIXEL,
    style: {
      fontFamily: FONT_FAMILY,
      fontSize: floorTextStyle.size,
      fill: floorTextStyle.colour,
      fontWeight: floorTextStyle.weight ?? "400",
      align: floorTextStyle.align ?? "left",
      letterSpacing: floorTextStyle.letterSpacing ?? 0,
      wordWrap: floorTextStyle.wrapWidth !== undefined,
      wordWrapWidth: floorTextStyle.wrapWidth ?? 0,
      lineHeight: Math.round(floorTextStyle.size * LINE_HEIGHT_RATIO),
    },
  });
}
