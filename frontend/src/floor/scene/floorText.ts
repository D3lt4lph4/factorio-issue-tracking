// How text is drawn on the floor: one font, rendered sharp enough to stay readable when zoomed in.
import { Text } from "pixi.js";
import { FONT_FAMILY } from "./floorPalette";

export interface FloorTextStyle {
  size: number;
  colour: number;
  weight?: "400" | "600" | "700";
  wrapWidth?: number;
  align?: "left" | "center";
  letterSpacing?: number;
}

export function floorText(text: string, style: FloorTextStyle): Text {
  return new Text({
    text,
    resolution: 3,
    style: {
      fontFamily: FONT_FAMILY,
      fontSize: style.size,
      fill: style.colour,
      fontWeight: style.weight ?? "400",
      align: style.align ?? "left",
      letterSpacing: style.letterSpacing ?? 0,
      wordWrap: style.wrapWidth !== undefined,
      wordWrapWidth: style.wrapWidth ?? 0,
      lineHeight: Math.round(style.size * 1.2),
    },
  });
}
