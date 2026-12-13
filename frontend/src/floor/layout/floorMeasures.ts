// Sizes on the tile grid, in tiles: one tile is one floor tile. Positions are computed from these; drawing code multiplies by the tile size.

/** Room around the whole floor. */
export const FLOOR_MARGIN = 1;

/** A row is the band of one line; its belt runs at the row's centre. */
export const ROW_ABOVE = 3.5;
export const ROW_BELOW = 3.5;

export const MACHINE_HEIGHT = 3;
export const MACHINE_MIN_WIDTH = 3;
/** The top of a machine holds its status light and state; the places sit below. */
export const MACHINE_HEADER = 1;
export const SLOT_SIZE = 0.6;
export const SLOT_PITCH = 0.75;

export const BELT_WIDTH = 1;
export const BELT_MIN_LENGTH = 2;
export const BELT_MAX_LENGTH = 6;
/** Waiting items keep this gap from the station they wait for. */
export const PILE_GAP = 0.25;

export const ITEM_SIZE = 0.38;
/** Distance between two waiting items along the belt; two items fit across it. */
export const ITEM_PITCH = 0.5;
export const ITEM_LANE_OFFSET = 0.22;

export const MERGER_SIZE = 1;
/** The storage tank before a line's first belt; as tall as a machine. */
export const TANK_WIDTH = 3;
export const TANK_HEIGHT = 3;
export const RELEASED_CHEST_SIZE = 3;
export const EXIT_CHEST_SIZE = 1;
/** Width given to each exit chest and its name, beside the last station. */
export const EXIT_SLOT = 3;
/** Shortest belt after a line's last station. */
export const OUT_BELT_MIN_LENGTH = 1;
