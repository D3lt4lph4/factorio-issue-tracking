// Turns the configuration and a floor snapshot into positions on the tile grid: measures the factories, places them, and joins all they hold.
// Pure TypeScript: no drawing library, no Vue, no fetching.
import type { FloorConfiguration } from "../../api/generated/FloorConfiguration";
import type { FloorSnapshot } from "../../api/generated/FloorSnapshot";
import { formFactories } from "./factoryFormation";
import {
  type ColumnFactoryContentLayout,
  type FactoryLayout,
  type GroupLayout,
  layColumnFactory,
  layMainFactory,
  type MainFactoryContentLayout,
  measureColumnFactory,
  type MeasuredColumnFactory,
  type MeasuredMainFactory,
  measureMainFactory,
} from "./factoryLayout";
import type { BeltJunctionLayout, FedLineLayout, MergerLayout } from "./feederLayout";
import { FACTORY_GAP, FLOOR_MARGIN, RAIL_WIDTH, YARD_WIDTH } from "./floorMeasures";
import type { Rect } from "./geometry";
import type {
  BeltLayout,
  ChestLayout,
  ColumnLayout,
  ItemLayout,
  LineNameLayout,
  ParkedTankLayout,
  RowLayout,
  SiloLayout,
  SpillLayout,
  StationLayout,
  StorageLayout,
} from "./line/lineLayout";
import { lineTree } from "./lineTree";
import { linesWithFloor } from "./lineWithFloor";
import type { OreLayout } from "./oreLayout";
import { layTracks, type RailLayout, type StationPlatformLayout, type TrackLayout, type TracksLayout } from "./trackLayout";

/** Everything that stands on the floor, one list per kind of thing. */
export interface FloorLayout {
  width: number;
  height: number;
  lineNames: LineNameLayout[];
  /** The lines flowing east. */
  rows: RowLayout[];
  belts: BeltLayout[];
  junctions: BeltJunctionLayout[];
  stations: StationLayout[];
  items: ItemLayout[];
  mergers: MergerLayout[];
  chests: ChestLayout[];
  silos: SiloLayout[];
  rails: RailLayout[];
  /** The lines flowing south or north. */
  columns: ColumnLayout[];
  groups: GroupLayout[];
  storages: StorageLayout[];
  spills: SpillLayout[];
  parkedTanks: ParkedTankLayout[];
  ores: OreLayout[];
  /** The main factory first, then the column factories from top to bottom. */
  factories: FactoryLayout[];
  /** One track per pair of factories: three with three factories, one with two, none with one. */
  tracks: TrackLayout[];
  /** The platforms built for the trains inside the factories. */
  stationPlatforms: StationPlatformLayout[];
  /** The ground everything stands on, the factories and the tracks; it may start left of or above the factories. */
  bounds: Rect;
}

/**
 * The factories stand far apart, each pair linked by a closed track: the main one on the left, and right of it the column factories,
 * one above the other.
 */
export function layoutFloor(floorConfiguration: FloorConfiguration, floorSnapshot: FloorSnapshot): FloorLayout {
  const measuredFactories = measureFactories(floorConfiguration, floorSnapshot);
  const { mainFactoryContentLayout, columnFactoryContentLayouts } = layFactories(measuredFactories);
  const tracksLayout = layTracks(mainFactoryContentLayout ? mainFactoryContentLayout.factoryLayout : null, columnFactoryContentLayouts);
  return joinFactories({ mainFactoryContentLayout, columnFactoryContentLayouts, tracksLayout });
}

/** The factories with the ground each needs. */
interface MeasuredFactories {
  /** Null when the floor has no main factory. */
  measuredMainFactory: MeasuredMainFactory | null;
  /** The left wall of the column factories. */
  columnFactoriesLeft: number;
  /** From top to bottom. */
  measuredColumnFactories: MeasuredColumnFactory[];
}

function measureFactories(floorConfiguration: FloorConfiguration, floorSnapshot: FloorSnapshot): MeasuredFactories {
  const { formedMainFactory, formedColumnFactories } = formFactories(floorConfiguration.lines, lineTree(linesWithFloor(floorConfiguration, floorSnapshot)));
  const measuredMainFactory = measureMainFactory({
    formedMainFactory,
    orePatches: floorSnapshot.ore_patches,
    hasTracks: formedColumnFactories.length > 0,
  });
  const columnFactoriesLeft = measuredMainFactory ? Math.ceil(measuredMainFactory.size.width) + FACTORY_GAP : 0;
  return {
    measuredMainFactory,
    columnFactoriesLeft,
    measuredColumnFactories: formedColumnFactories.map((formedColumnFactory) => measureColumnFactory(formedColumnFactory, columnFactoriesLeft)),
  };
}

/** The factories laid out. */
interface LaidFactories {
  /** Null when the floor has no main factory. */
  mainFactoryContentLayout: MainFactoryContentLayout | null;
  /** From top to bottom. */
  columnFactoryContentLayouts: ColumnFactoryContentLayout[];
}

/** The shorter of the main factory and of the stack of column factories is centred on the other. */
function layFactories({ measuredMainFactory, columnFactoriesLeft, measuredColumnFactories }: MeasuredFactories): LaidFactories {
  const { distancesFromStackTop, stackHeight } = stackColumnFactories(measuredColumnFactories);
  const mainHeight = measuredMainFactory ? measuredMainFactory.size.height : 0;
  const mainTop = Math.max(0, Math.round((stackHeight - mainHeight) / 2));
  const stackTop = Math.max(0, Math.round((mainHeight - stackHeight) / 2));
  const columnFactoryWidth = columnFactoryWidthFor(measuredColumnFactories);
  return {
    mainFactoryContentLayout: measuredMainFactory ? layMainFactory(measuredMainFactory, mainTop) : null,
    columnFactoryContentLayouts: measuredColumnFactories.map((measuredColumnFactory, stackIndex) =>
      layColumnFactory(measuredColumnFactory, {
        x: columnFactoriesLeft,
        y: stackTop + distancesFromStackTop[stackIndex]!,
        w: columnFactoryWidth,
        h: measuredColumnFactory.height,
      }),
    ),
  };
}

/** The column factories one above the other: how far under the top of the first one each stands, and the height they take together. */
function stackColumnFactories(measuredColumnFactories: MeasuredColumnFactory[]): { distancesFromStackTop: number[]; stackHeight: number } {
  const distancesFromStackTop: number[] = [];
  let stackHeight = 0;
  let nextDistanceFromStackTop = 0;
  for (const { height } of measuredColumnFactories) {
    distancesFromStackTop.push(nextDistanceFromStackTop);
    stackHeight = nextDistanceFromStackTop + height;
    nextDistanceFromStackTop += Math.ceil(height) + FACTORY_GAP;
  }
  return { distancesFromStackTop, stackHeight };
}

/** All are as wide as the widest one; several also share a track through their yards. */
function columnFactoryWidthFor(measuredColumnFactories: MeasuredColumnFactory[]): number {
  const widestGroupsWidth = Math.max(0, ...measuredColumnFactories.map(({ groupsWidth }) => groupsWidth));
  const yardWidth = measuredColumnFactories.length > 1 ? YARD_WIDTH : 0;
  return widestGroupsWidth + yardWidth + 2 * FLOOR_MARGIN;
}

function joinFactories({ mainFactoryContentLayout, columnFactoryContentLayouts, tracksLayout }: LaidFactories & { tracksLayout: TracksLayout }): FloorLayout {
  const factoryLayouts = columnFactoryContentLayouts.map(({ factoryLayout }) => factoryLayout);
  if (mainFactoryContentLayout) {
    factoryLayouts.unshift(mainFactoryContentLayout.factoryLayout);
  }
  const fedLineLayouts: FedLineLayout[] = [
    ...(mainFactoryContentLayout ? mainFactoryContentLayout.fedLineLayouts : []),
    ...columnFactoryContentLayouts.flatMap(({ lineLayouts }) => lineLayouts.map((lineLayout) => ({ lineLayout, mergingLayout: null }))),
  ];
  const lineLayouts = fedLineLayouts.map(({ lineLayout }) => lineLayout);
  const mergingLayouts = fedLineLayouts.flatMap(({ mergingLayout }) => mergingLayout ?? []);
  return {
    width: Math.max(...factoryLayouts.map(({ rect }) => rect.x + rect.w)),
    height: Math.max(...factoryLayouts.map(({ rect }) => rect.y + rect.h)),
    lineNames: lineLayouts.map(({ lineNameLayout }) => lineNameLayout),
    rows: lineLayouts.flatMap(({ rowLayout }) => rowLayout ?? []),
    // The belts collecting into a line come right before its own.
    belts: fedLineLayouts.flatMap(({ lineLayout, mergingLayout }) => [...(mergingLayout ? mergingLayout.collectingBeltLayouts : []), ...lineLayout.beltLayouts]),
    junctions: mergingLayouts.flatMap(({ beltJunctionLayouts }) => beltJunctionLayouts),
    stations: lineLayouts.flatMap(({ stationLayouts }) => stationLayouts),
    items: lineLayouts.flatMap(({ itemLayouts }) => itemLayouts),
    mergers: mergingLayouts.map(({ mergerLayout }) => mergerLayout),
    chests: lineLayouts.flatMap(({ chestLayouts }) => chestLayouts),
    silos: lineLayouts.map(({ siloLayout }) => siloLayout),
    rails: tracksLayout.railLayouts,
    columns: lineLayouts.flatMap(({ columnLayout }) => columnLayout ?? []),
    groups: columnFactoryContentLayouts.flatMap(({ groupLayouts }) => groupLayouts),
    storages: lineLayouts.flatMap(({ storageLayout }) => storageLayout ?? []),
    spills: lineLayouts.flatMap(({ spillLayout }) => spillLayout ?? []),
    parkedTanks: lineLayouts.flatMap(({ parkedTankLayouts }) => parkedTankLayouts),
    ores: mainFactoryContentLayout ? mainFactoryContentLayout.oreLayouts : [],
    factories: factoryLayouts,
    tracks: tracksLayout.trackLayouts,
    stationPlatforms: tracksLayout.stationPlatformLayouts,
    bounds: groundBounds(factoryLayouts, tracksLayout),
  };
}

/** The smallest rectangle around the factories, the rails and the ground of the tracks. */
function groundBounds(factoryLayouts: FactoryLayout[], { railLayouts, trackLayouts }: TracksLayout): Rect {
  const groundRects = [
    ...factoryLayouts.map(({ rect }) => rect),
    ...railLayouts.map(({ rect }) => rect),
    ...trackLayouts.flatMap(({ corners }) =>
      corners.map(({ x, y }) => ({ x: x - RAIL_WIDTH / 2, y: y - RAIL_WIDTH / 2, w: RAIL_WIDTH, h: RAIL_WIDTH })),
    ),
  ];
  const leftX = Math.min(...groundRects.map(({ x }) => x));
  const topY = Math.min(...groundRects.map(({ y }) => y));
  const rightX = Math.max(...groundRects.map(({ x, w }) => x + w));
  const bottomY = Math.max(...groundRects.map(({ y, h }) => y + h));
  return { x: leftX, y: topY, w: rightX - leftX, h: bottomY - topY };
}
