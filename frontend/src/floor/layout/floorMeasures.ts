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
/** The rocket silo at the end of a line that ends; as tall as a machine. */
export const SILO_SIZE = 3;
/** The silo of a line that feeds another, below its last belt; it takes one exit slot. */
export const SMALL_SILO_SIZE = 2;
export const EXIT_CHEST_SIZE = 1;
/** Width given to each exit chest and its name, and to a small silo, beside the last station. */
export const EXIT_SLOT = 3;
/** The patch of ground below a line's first belt where its spilled items lie; no wider than the shortest belt. */
export const SPILL_WIDTH = 2;
export const SPILL_HEIGHT = 1.5;
/** A parked tank of a line, beside its storage, the length of the pipe between the two, and the gap between two tanks of one line. */
export const PARKED_WIDTH = 2;
export const PARKED_HEIGHT = 1.5;
export const PARKED_PIPE = 0.5;
export const PARKED_GAP = 0.25;
/** The strip left of the lines holding the ore patches, wide enough for the largest patch and a gap. */
export const ORE_STRIP_WIDTH = 6;
export const ORE_MIN_SIDE = 1.5;
export const ORE_MAX_SIDE = 5;
/** Room above each ore patch for its name. */
export const ORE_NAME_ROOM = 1.5;
/** The track under the platforms of the lines shipping by train, and the gap between a platform and it. */
export const RAIL_WIDTH = 2;
export const RAIL_GAP = 0.25;
/** A column (a line shipping by train): room above it for its name and its storage's, the gap to the next column and to the next group, and the room above a group for its name. */
export const COLUMN_NAME_ROOM = 1.75;
export const COLUMN_GAP = 1;
export const GROUP_GAP = 2.5;
export const GROUP_NAME_ROOM = 1.5;
/** The open ground between two factories, where the tracks run. */
export const FACTORY_GAP = 60;
/** A track outside a factory keeps this far from its wall; the one leaving the main factory's east wall turns this far from it. */
export const TRACK_CLEARANCE = 4;
export const TRACK_PAST_MAIN = 5;
/** The strip of free ground along a factory's east wall where a track runs beside a platform built for its trains. */
export const YARD_WIDTH = 7;
/** Between a platform of a yard and the ground of its track. */
export const PLATFORM_GAP = 0.25;
/** A main factory holding two tracks and their platforms is at least this tall. */
export const MAIN_MIN_HEIGHT = 14;
/** Shortest belt after a line's last station. */
export const OUT_BELT_MIN_LENGTH = 1;
