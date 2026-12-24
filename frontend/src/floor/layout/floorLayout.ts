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
  const { mainFactory, factoryUp, factoryDown } = layFactories(measuredFactories);
  const tracksLayout = layTracks({ mainRect: mainFactory ? mainFactory.factoryLayout.rect : null, factoryUp, factoryDown });
  return joinFactories({ mainFactory, factoryUp, factoryDown, tracksLayout });
}

/** The factories with the ground each needs; null for one the floor does not have. */
interface MeasuredFactories {
  main: MeasuredMainFactory | null;
  /** The left wall of the column factories. */
  columnFactoriesLeft: number;
  up: MeasuredColumnFactory | null;
  down: MeasuredColumnFactory | null;
}

function measureFactories(factory: Factory, floorSnapshot: FloorSnapshot): MeasuredFactories {
  const lineNodes = lineTree(linesWithFloor(factory, floorSnapshot));
  const columnLines = lineNodes.filter(isColumn).map(({ lineWithFloor }) => lineWithFloor);
  const columnKeys = new Set(columnLines.map(({ line }) => line.key));
  const main = measureMainFactory({
    lineKeys: factory.lines.map((line) => line.key).filter((lineKey) => !columnKeys.has(lineKey)),
    lineNodes: lineNodes.filter((lineNode) => !isColumn(lineNode)),
    orePatches: floorSnapshot.ore_patches,
    hasTracks: columnLines.length > 0,
  });
  const columnFactoriesLeft = main ? Math.ceil(main.size.width) + FACTORY_GAP : 0;
  const measureColumns = (columnFlow: ColumnFlow) =>
    measureColumnFactory({
      columnFlow,
      columnLines: columnLines.filter(({ line }) => line.flows === columnFlow),
      factoryLeft: columnFactoriesLeft,
    });
  return { main, columnFactoriesLeft, up: measureColumns("up"), down: measureColumns("down") };
}

/** A line that ends and ships by train. */
function isColumn({ lineWithFloor }: LineNode): boolean {
  return lineWithFloor.line.ships_by === "train";
}

/** The factories laid out; null for one the floor does not have. */
interface LaidFactories {
  mainFactory: MainFactoryContentLayout | null;
  factoryUp: ColumnFactoryContentLayout | null;
  factoryDown: ColumnFactoryContentLayout | null;
}

function layFactories({ main, columnFactoriesLeft, up, down }: MeasuredFactories): LaidFactories {
  const { mainTop, upTop, downTop } = factoryTops({ main, up, down });
  const columnFactoryRect = ({ groupsWidth, height }: MeasuredColumnFactory, factoryTop: number): Rect => {
    let contentWidth = groupsWidth;
    if (up && down) {
      // The two share a track through their yards: they are as wide as the wider one, plus the yard.
      contentWidth = Math.max(up.groupsWidth, down.groupsWidth) + YARD_WIDTH;
    }
    return { x: columnFactoriesLeft, y: factoryTop, w: contentWidth + 2 * FLOOR_MARGIN, h: height };
  };
  return {
    mainFactory: main ? layMainFactory(main, mainTop) : null,
    factoryUp: up ? layColumnFactory(up, columnFactoryRect(up, upTop)) : null,
    factoryDown: down ? layColumnFactory(down, columnFactoryRect(down, downTop)) : null,
  };
}

/** The column factories stand one above the other; the shorter of the main factory and of these two together is centred on the other. */
function factoryTops({ main, up, down }: Pick<MeasuredFactories, "main" | "up" | "down">): { mainTop: number; upTop: number; downTop: number } {
  const mainHeight = main ? main.size.height : 0;
  const upHeight = up ? up.height : 0;
  const downOffset = up ? Math.ceil(up.height) + FACTORY_GAP : 0;
  const stackHeight = down ? downOffset + down.height : upHeight;
  const mainTop = Math.max(0, Math.round((stackHeight - mainHeight) / 2));
  const stackTop = Math.max(0, Math.round((mainHeight - stackHeight) / 2));
  return { mainTop, upTop: stackTop, downTop: stackTop + downOffset };
}

function joinFactories({ mainFactory, factoryUp, factoryDown, tracksLayout }: LaidFactories & { tracksLayout: TracksLayout }): FloorLayout {
  const columnFactories = [factoryUp, factoryDown].filter((columnFactory) => columnFactory !== null);
  const factoryLayouts = columnFactories.map(({ factoryLayout }) => factoryLayout);
  if (mainFactory) {
    factoryLayouts.unshift(mainFactory.factoryLayout);
  }
  const fedLineLayouts: FedLineLayout[] = [
    ...(mainFactory ? mainFactory.fedLineLayouts : []),
    ...columnFactories.flatMap(({ lineLayouts }) => lineLayouts.map((lineLayout) => ({ lineLayout, merging: null }))),
  ];
  const lineLayouts = fedLineLayouts.map(({ lineLayout }) => lineLayout);
  const mergings = fedLineLayouts.flatMap(({ merging }) => merging ?? []);
  return {
    width: Math.max(...factoryLayouts.map(({ rect }) => rect.x + rect.w)),
    height: Math.max(...factoryLayouts.map(({ rect }) => rect.y + rect.h)),
    lineNames: lineLayouts.map(({ lineName }) => lineName),
    rows: lineLayouts.flatMap(({ row }) => row ?? []),
    // The belts collecting into a line come right before its own.
    belts: fedLineLayouts.flatMap(({ lineLayout, merging }) => [...(merging ? merging.collectingBelts : []), ...lineLayout.belts]),
    junctions: mergings.flatMap(({ junctions }) => junctions),
    stations: lineLayouts.flatMap(({ stations }) => stations),
    items: lineLayouts.flatMap(({ items }) => items),
    mergers: mergings.map(({ merger }) => merger),
    chests: lineLayouts.flatMap(({ chests }) => chests),
    silos: lineLayouts.map(({ silo }) => silo),
    rails: tracksLayout.rails,
    columns: lineLayouts.flatMap(({ column }) => column ?? []),
    groups: columnFactories.flatMap(({ groupLayouts }) => groupLayouts),
    storages: lineLayouts.flatMap(({ storage }) => storage ?? []),
    spills: lineLayouts.flatMap(({ spill }) => spill ?? []),
    parkedTanks: lineLayouts.flatMap(({ parkedTanks }) => parkedTanks),
    ores: mainFactory ? mainFactory.oreLayouts : [],
    factories: factoryLayouts,
    tracks: tracksLayout.tracks,
    stationPlatforms: tracksLayout.stationPlatforms,
    bounds: groundBounds(factoryLayouts, tracksLayout),
  };
}

/** The smallest rectangle around the factories, the rails and the ground of the tracks. */
function groundBounds(factoryLayouts: FactoryLayout[], { rails, tracks }: TracksLayout): Rect {
  const groundRects = [
    ...factoryLayouts.map(({ rect }) => rect),
    ...rails.map(({ rect }) => rect),
    ...tracks.flatMap(({ corners }) =>
      corners.map(({ x, y }) => ({ x: x - RAIL_WIDTH / 2, y: y - RAIL_WIDTH / 2, w: RAIL_WIDTH, h: RAIL_WIDTH })),
    ),
  ];
  const leftX = Math.min(...groundRects.map(({ x }) => x));
  const topY = Math.min(...groundRects.map(({ y }) => y));
  const rightX = Math.max(...groundRects.map(({ x, w }) => x + w));
  const bottomY = Math.max(...groundRects.map(({ y, h }) => y + h));
  return { x: leftX, y: topY, w: rightX - leftX, h: bottomY - topY };
}
