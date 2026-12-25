// Turns the configuration and a floor snapshot into positions on the tile grid: measures the factories, places them, and joins all they hold.
// Pure TypeScript: no drawing library, no Vue, no fetching.
import type { ColumnFlow } from "../../api/generated/ColumnFlow";
import type { Factory } from "../../api/generated/Factory";
import type { FloorSnapshot } from "../../api/generated/FloorSnapshot";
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
import { type LineNode, lineTree } from "./lineTree";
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
  /** The main factory first, then the columns flowing up, then those flowing down. */
  factories: FactoryLayout[];
  /** One track per pair of factories: three with three factories, one with two, none with one. */
  tracks: TrackLayout[];
  /** The platforms built for the trains inside the factories. */
  stationPlatforms: StationPlatformLayout[];
  /** The ground everything stands on, the factories and the tracks; it may start left of or above the factories. */
  bounds: Rect;
}

/**
 * The floor holds up to three factories far apart, each pair linked by a closed track: the main one on the left, and right of it the
 * lines that ship by train, those flowing up in the upper one, those flowing down in the lower one.
 */
export function layoutFloor(factory: Factory, floorSnapshot: FloorSnapshot): FloorLayout {
  const measuredFactories = measureFactories(factory, floorSnapshot);
  const { mainFactoryContentLayout, columnFactoryContentLayoutUp, columnFactoryContentLayoutDown } = layFactories(measuredFactories);
  const tracksLayout = layTracks({
    mainRect: mainFactoryContentLayout ? mainFactoryContentLayout.factoryLayout.rect : null,
    trackedColumnFactoryUp: columnFactoryContentLayoutUp,
    trackedColumnFactoryDown: columnFactoryContentLayoutDown,
  });
  return joinFactories({ mainFactoryContentLayout, columnFactoryContentLayoutUp, columnFactoryContentLayoutDown, tracksLayout });
}

/** The factories with the ground each needs; null for one the floor does not have. */
interface MeasuredFactories {
  measuredMainFactory: MeasuredMainFactory | null;
  /** The left wall of the column factories. */
  columnFactoriesLeft: number;
  measuredColumnFactoryUp: MeasuredColumnFactory | null;
  measuredColumnFactoryDown: MeasuredColumnFactory | null;
}

function measureFactories(factory: Factory, floorSnapshot: FloorSnapshot): MeasuredFactories {
  const lineNodes = lineTree(linesWithFloor(factory, floorSnapshot));
  const columnLinesWithFloor = lineNodes.filter(isColumn).map(({ lineWithFloor }) => lineWithFloor);
  const columnKeys = new Set(columnLinesWithFloor.map(({ line }) => line.key));
  const measuredMainFactory = measureMainFactory({
    lineKeys: factory.lines.map((line) => line.key).filter((lineKey) => !columnKeys.has(lineKey)),
    lineNodes: lineNodes.filter((lineNode) => !isColumn(lineNode)),
    orePatches: floorSnapshot.ore_patches,
    hasTracks: columnLinesWithFloor.length > 0,
  });
  const columnFactoriesLeft = measuredMainFactory ? Math.ceil(measuredMainFactory.size.width) + FACTORY_GAP : 0;
  const measureColumns = (columnFlow: ColumnFlow) =>
    measureColumnFactory({
      columnFlow,
      columnLinesWithFloor: columnLinesWithFloor.filter(({ line }) => line.flows === columnFlow),
      factoryLeft: columnFactoriesLeft,
    });
  return { measuredMainFactory, columnFactoriesLeft, measuredColumnFactoryUp: measureColumns("up"), measuredColumnFactoryDown: measureColumns("down") };
}

/** A line that ends and ships by train. */
function isColumn({ lineWithFloor }: LineNode): boolean {
  return lineWithFloor.line.ships_by === "train";
}

/** The factories laid out; null for one the floor does not have. */
interface LaidFactories {
  mainFactoryContentLayout: MainFactoryContentLayout | null;
  columnFactoryContentLayoutUp: ColumnFactoryContentLayout | null;
  columnFactoryContentLayoutDown: ColumnFactoryContentLayout | null;
}

function layFactories({ measuredMainFactory, columnFactoriesLeft, measuredColumnFactoryUp, measuredColumnFactoryDown }: MeasuredFactories): LaidFactories {
  const { mainTop, upTop, downTop } = factoryTops({ measuredMainFactory, measuredColumnFactoryUp, measuredColumnFactoryDown });
  const columnFactoryRect = ({ groupsWidth, height }: MeasuredColumnFactory, factoryTop: number): Rect => {
    let contentWidth = groupsWidth;
    if (measuredColumnFactoryUp && measuredColumnFactoryDown) {
      // The two share a track through their yards: they are as wide as the wider one, plus the yard.
      contentWidth = Math.max(measuredColumnFactoryUp.groupsWidth, measuredColumnFactoryDown.groupsWidth) + YARD_WIDTH;
    }
    return { x: columnFactoriesLeft, y: factoryTop, w: contentWidth + 2 * FLOOR_MARGIN, h: height };
  };
  return {
    mainFactoryContentLayout: measuredMainFactory ? layMainFactory(measuredMainFactory, mainTop) : null,
    columnFactoryContentLayoutUp: measuredColumnFactoryUp ? layColumnFactory(measuredColumnFactoryUp, columnFactoryRect(measuredColumnFactoryUp, upTop)) : null,
    columnFactoryContentLayoutDown: measuredColumnFactoryDown ? layColumnFactory(measuredColumnFactoryDown, columnFactoryRect(measuredColumnFactoryDown, downTop)) : null,
  };
}

/** The column factories stand one above the other; the shorter of the main factory and of these two together is centred on the other. */
function factoryTops({ measuredMainFactory, measuredColumnFactoryUp, measuredColumnFactoryDown }: Omit<MeasuredFactories, "columnFactoriesLeft">): { mainTop: number; upTop: number; downTop: number } {
  const mainHeight = measuredMainFactory ? measuredMainFactory.size.height : 0;
  const upHeight = measuredColumnFactoryUp ? measuredColumnFactoryUp.height : 0;
  const downOffset = measuredColumnFactoryUp ? Math.ceil(measuredColumnFactoryUp.height) + FACTORY_GAP : 0;
  const stackHeight = measuredColumnFactoryDown ? downOffset + measuredColumnFactoryDown.height : upHeight;
  const mainTop = Math.max(0, Math.round((stackHeight - mainHeight) / 2));
  const stackTop = Math.max(0, Math.round((mainHeight - stackHeight) / 2));
  return { mainTop, upTop: stackTop, downTop: stackTop + downOffset };
}

function joinFactories({ mainFactoryContentLayout, columnFactoryContentLayoutUp, columnFactoryContentLayoutDown, tracksLayout }: LaidFactories & { tracksLayout: TracksLayout }): FloorLayout {
  const columnFactoryContentLayouts = [columnFactoryContentLayoutUp, columnFactoryContentLayoutDown].filter((columnFactoryContentLayout) => columnFactoryContentLayout !== null);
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
