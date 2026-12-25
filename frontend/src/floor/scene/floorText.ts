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

export function floorText(floorTextStyle: FloorTextStyle): Text {
  return new Text({
    resolution: 3,
    style: {
      fontFamily: FONT_FAMILY,
      fontSize: floorTextStyle.size,
      fill: floorTextStyle.colour,
      fontWeight: floorTextStyle.weight ?? "400",
      align: floorTextStyle.align ?? "left",
      letterSpacing: floorTextStyle.letterSpacing ?? 0,
      wordWrap: floorTextStyle.wrapWidth !== undefined,
      wordWrapWidth: floorTextStyle.wrapWidth ?? 0,
      lineHeight: Math.round(floorTextStyle.size * 1.2),
    },
  });
}
