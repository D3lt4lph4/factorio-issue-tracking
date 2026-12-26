// Sizes on the tile grid, in tiles: one tile is one floor tile. Positions are computed from these; drawing code multiplies by the tile size.

/** Belts lie on whole tiles, so their centre lines are half a tile further. */
export const HALF_TILE: number = 0.5;

/** Between the wall of a factory and what it holds. */
export const FLOOR_MARGIN: number = 1;

/** A line flowing east has a band of ground, its row: from the centre line of its belts up to the top of the band. */
export const ROW_ABOVE: number = 3.5;
/** From the centre line of the belts down to the bottom of the band. */
export const ROW_BELOW: number = 3.5;
/** The name of a line flowing east, from the start of its first part. */
export const LINE_NAME_AFTER_ROW_START: number = 0.3;
/** The name of a line flowing east, from the top of its band. */
export const LINE_NAME_BELOW_ROW_TOP: number = 0.3;

export const MACHINE_HEIGHT: number = 3;
export const MACHINE_MIN_WIDTH: number = 3;
/** The top of a machine holds its status light and state; the places sit below. */
export const MACHINE_HEADER_HEIGHT: number = 1;
/** Kept free beside the places inside a machine, both sides together. */
export const MACHINE_SIDE_ROOM: number = 1;
/** The rows of places in a machine with more than one place. */
export const PLACE_ROW_COUNT: number = 2;
/** The side of one place inside a machine. */
export const SLOT_SIZE: number = 0.6;
/** From the centre of one place to the centre of the next. */
export const SLOT_PITCH: number = 0.75;

export const BELT_WIDTH: number = 1;
export const BELT_MIN_LENGTH: number = 2;
export const BELT_MAX_LENGTH: number = 6;
/** Shortest belt after the last station of a line flowing east. */
export const OUT_BELT_MIN_LENGTH: number = 1;
/** Between a belt and what stands beside it: exit chests, small silo, spilled items. */
export const GAP_BESIDE_BELT: number = 0.5;
/** Between the last station of a line and what stands after it beside the last belt: exit chests, small silo. On a line flowing east. */
export const GAP_AFTER_LAST_STATION: number = 0.5;

/** Waiting items keep this gap from the station they wait for. */
export const PILE_GAP: number = 0.25;
/** Belt left free behind the waiting items, so that a full belt does not look crammed. */
export const FREE_BELT_LENGTH_BEHIND_PILE: number = 0.75;
export const WORK_ITEM_SIZE: number = 0.38;
/** Distance between two waiting items along the belt. */
export const WORK_ITEM_PITCH: number = 0.5;
/** How many waiting items lie side by side across the belt. */
export const WORK_ITEM_COUNT_ACROSS_BELT: number = 2;
/** From the centre line of the belt to the centre of each of two items side by side. */
export const WORK_ITEM_LANE_OFFSET: number = 0.22;

export const MERGER_SIZE: number = 1;
/** The storage tank before a line's first belt. */
export const TANK_WIDTH: number = 3;
/** As tall as a machine. */
export const TANK_HEIGHT: number = 3;
/** The rocket silo or platform at the end of a line that ends; as tall as a machine. */
export const SILO_SIZE: number = 3;
/** The silo of a line that feeds another, below its last belt; it takes one exit slot. */
export const SMALL_SILO_SIZE: number = 2;
export const EXIT_CHEST_SIZE: number = 1;
/** On a line flowing east: the width given to each exit chest and its name, and to a small silo, beside the last station. */
export const EXIT_SLOT_LENGTH: number = 3;
/** The name of an exit, written under its chest from the left of it, is wrapped to this width. */
export const EXIT_NAME_WIDTH: number = 2.6;
/** The room under an exit chest for its name, of up to four lines. */
export const EXIT_NAME_ROOM_HEIGHT: number = 1.5;
/** Between two exit chests of a column, which stand one above the other: from the name of one to the next chest. */
export const GAP_BETWEEN_EXITS_OF_COLUMN: number = 0.5;
/** On a column: the height given to each exit chest and its name, and the gap to the next. */
export const EXIT_SLOT_LENGTH_ON_COLUMN: number = EXIT_CHEST_SIZE + EXIT_NAME_ROOM_HEIGHT + GAP_BETWEEN_EXITS_OF_COLUMN;
/** On a column: above each station, beside the belt, for its name. The last station keeps the same gap to the exit chests, or to the room for the name of the platform or silo, whichever way the column flows. */
export const STATION_NAME_ROOM_HEIGHT: number = 1;
/** On a column: right of each machine, for the warning about its work items. The end of the warning reaches into the gap beside the column. */
export const STATION_WARNING_ROOM_WIDTH: number = 1.5;
/** Beside the end of the last belt of a column: the name of its platform or silo is written there. */
export const PLATFORM_NAME_ROOM_HEIGHT: number = 1;

/** The patch of ground beside a line's first belt where its spilled items lie; no wider than the shortest belt. */
export const SPILL_WIDTH: number = 2;
export const SPILL_HEIGHT: number = 1.5;

/** A parked tank of a line. */
export const PARKED_WIDTH: number = 2;
export const PARKED_HEIGHT: number = 1.5;
/** The length of the pipe between a parked tank and what it stands beside, on a line flowing south or north. */
export const PARKED_PIPE_LENGTH: number = 0.5;
/** The same on a line flowing east: only half of the pipe shows. */
export const PARKED_PIPE_LENGTH_ON_ROW: number = PARKED_PIPE_LENGTH / 2;
/** Between two parked tanks of one line. */
export const PARKED_GAP: number = 0.25;

export const ORE_MIN_SIDE: number = 1.5;
export const ORE_MAX_SIDE: number = 5;
/** The side of an ore patch before its work items make it grow. */
export const ORE_SIDE_BEFORE_GROWTH: number = 1;
/** By how much the square root of the count of a patch rises for its side to grow by one tile. */
export const ORE_COUNT_ROOT_PER_TILE: number = 4;
/** Between the largest ore patch and the lines. */
export const GAP_AFTER_ORE: number = 1;
/** The strip left of the lines holding the ore patches. */
export const ORE_STRIP_WIDTH: number = ORE_MAX_SIDE + GAP_AFTER_ORE;
/** Room above each ore patch for its name. */
export const ORE_NAME_ROOM_HEIGHT: number = 1.5;

/** The width of a track, and of the ground it covers. */
export const RAIL_WIDTH: number = 2;
/** Between a column's platform or silo and the nearest track. */
export const RAIL_GAP: number = 0.25;

/** The room of a column before its first part for its name and the name of its storage. */
export const COLUMN_NAME_ROOM_HEIGHT: number = 1.75;
/** The name of a column, from the left of the room the column takes; the longest ends as far from the right of it. */
export const COLUMN_NAME_AFTER_LEFT_EDGE: number = 0.1;
/** The name of a column flowing down, from the top of the room for its name. */
export const COLUMN_NAME_BELOW_ROOM_TOP: number = 0.2;
/** The name of a column flowing up, from the bottom of its storage: the storage's own name is written between the two. */
export const COLUMN_NAME_BELOW_STORAGE: number = 0.85;
/** Between two columns of one group. */
export const COLUMN_GAP: number = 1;
/** Between the last column of a group and the frame of the next group. */
export const GROUP_GAP: number = 2.5;
/** The room for the name of a group. */
export const GROUP_NAME_ROOM_HEIGHT: number = 1.5;
/** The name of a group, from the left of its frame. */
export const GROUP_NAME_AFTER_FRAME_LEFT: number = 0.4;
/** The name of a group flowing down, from the top of the room for its name. */
export const GROUP_NAME_BELOW_ROOM_TOP: number = 0.5;
/** Between the frame of a group and the columns at its two ends: the last launch or departure of the last one reaches into it. */
export const GAP_INSIDE_GROUP_FRAME: number = 0.5;
/** How far the frame of a group reaches beyond its platforms and silos. */
export const GROUP_FRAME_REACH_BEYOND_PLATFORMS: number = 0.1;
/** Between the frame of a group and the edge of the room for the names of the groups. */
export const GROUP_FRAME_GAP_INSIDE_NAME_ROOM: number = 0.25;

/** The open ground between two neighbouring zones that hold factories, and on each side of an empty zone column or row between them, before room is added for the lanes of the tracks. */
export const CORRIDOR_BASE_WIDTH: number = 60;
/** The side a zone column or a zone row without any factory keeps between two that have some. */
export const EMPTY_ZONE_SIDE: number = 30;
/** A track outside a factory keeps this far from its wall. */
export const TRACK_CLEARANCE: number = 4;
/** How much the corners of a track are rounded: a corner starts turning this far before it. */
export const TRACK_CORNER_RADIUS: number = 4;
/** Between the centre lines of two tracks side by side, in a corridor or a station: a track is straight again where it crosses the one next to it. */
export const TRACK_PITCH: number = TRACK_CORNER_RADIUS + RAIL_WIDTH / 2;
/** The strip of free ground along the east wall of a factory of rows where its first track runs beside a platform built for its trains. */
export const YARD_WIDTH: number = 7;
/** Between a platform of a yard and the ground of its track. */
export const PLATFORM_GAP: number = 0.25;
/** What each further track adds to a yard: its rails, its platform and the gaps on both sides of the platform. */
export const YARD_TRACK_PITCH: number = RAIL_WIDTH + PLATFORM_GAP + SILO_SIZE + PLATFORM_GAP;
