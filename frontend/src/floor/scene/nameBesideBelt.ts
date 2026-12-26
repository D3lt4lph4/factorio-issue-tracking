// The name of a station, a platform or a silo of a column, written right of the belt that touches it.
import type { Text } from "pixi.js";
import { BELT_WIDTH } from "../layout/floorMeasures";
import type { Rect } from "../layout/geometry";
import type { ColumnLayout } from "../layout/line/lineLayout";
import { fitName } from "./fitName";
import { TILE } from "./floorPalette";
import { GAP_BESIDE_COLUMN_EDGE } from "./nameText";

/** From the edge of the belt to the name. */
const NAME_GAP_BESIDE_BELT: number = 6;

/** Writes `name` in `nameText`, which is positioned from the top left corner of the named part, `partRect`, with its bottom at `nameBottomY`. */
export function writeNameBesideBelt({ nameText, name, partRect, columnLayout, nameBottomY }: {
  nameText: Text;
  name: string;
  partRect: Rect;
  columnLayout: ColumnLayout;
  nameBottomY: number;
}): void {
  const nameX: number = (columnLayout.x + BELT_WIDTH / 2 - partRect.x) * TILE + NAME_GAP_BESIDE_BELT;
  const columnRightX: number = (columnLayout.right - partRect.x) * TILE;
  fitName({ nameText, name, roomWidth: columnRightX - GAP_BESIDE_COLUMN_EDGE - nameX });
  nameText.position.set(nameX, nameBottomY);
}
