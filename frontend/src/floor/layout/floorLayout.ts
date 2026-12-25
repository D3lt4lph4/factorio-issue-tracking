// Turns the configuration and a floor snapshot into positions on the tile grid: measures the factories, places them, and joins all they hold.
// Pure TypeScript: no drawing library, no Vue, no fetching.
import type { FloorConfiguration } from "../../api/generated/FloorConfiguration";
import type { FloorSnapshot } from "../../api/generated/FloorSnapshot";
import { type ColumnFactoryContentLayout, type GroupLayout, layColumnFactory } from "./factory/columnFactoryLayout";
import { formFactories } from "./factory/factoryFormation";
import { type FactoryLayout, type MeasuredFactory, measureFactory } from "./factory/factoryLayout";
import { layRowFactory, type RowFactoryContentLayout } from "./factory/rowFactoryLayout";
import type { BeltJunctionLayout, FedLineLayout, MergerLayout } from "./feederLayout";
import { RAIL_WIDTH } from "./floorMeasures";
import type { Point, Rect } from "./geometry";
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
import { assignLanes, countLanes, lanePositions } from "./track/corridorLanes";
import { linkedFactoryPairs } from "./track/linkedFactoryPairs";
import { layStationPlatforms, layTrack, type StationPlatformLayout, type TrackLayout } from "./track/trackLayout";
import { routeTracks } from "./track/trackRoute";
import { factoryTopLeftPoint, layZoneGrid } from "./zone/zoneGrid";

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
  /** The lines flowing south or north. */
  columns: ColumnLayout[];
  groups: GroupLayout[];
  storages: StorageLayout[];
  spills: SpillLayout[];
  parkedTanks: ParkedTankLayout[];
  ores: OreLayout[];
  /** From the top zone row to the bottom one, and in a zone row from left to right. */
  factories: FactoryLayout[];
  /** They link the factories into one chain: one track fewer than there are factories. */
  tracks: TrackLayout[];
  /** The platforms built for the trains in the yards of the factories of rows. */
  stationPlatforms: StationPlatformLayout[];
  /** The ground everything stands on, the factories and the tracks; it may start left of or above the factories. */
  bounds: Rect;
}

/** The factories stand in their zones, linked into one chain by closed tracks. */
export function layoutFloor(floorConfiguration: FloorConfiguration, floorSnapshot: FloorSnapshot): FloorLayout {
  const measuredFactories = measureFactories(floorConfiguration, floorSnapshot);
  const trackRoutes = routeTracks(measuredFactories);
  const corridorLanes = assignLanes(trackRoutes);
  // The corridors are widened for the lanes that run in them, which moves the zones apart; only then does every lane have its place.
  const zoneGrid = layZoneGrid(measuredFactories, countLanes(corridorLanes));
  const lanePositionOfRun = lanePositions(corridorLanes, zoneGrid);
  return joinFactories({
    laidFactories: measuredFactories.map((measuredFactory) => layFactory(measuredFactory, factoryTopLeftPoint(measuredFactory.zone, zoneGrid))),
    trackLayouts: trackRoutes.map((trackRoute) => layTrack(trackRoute, lanePositionOfRun, zoneGrid)),
    stationPlatformLayouts: measuredFactories.flatMap((measuredFactory) => layStationPlatforms(measuredFactory, zoneGrid)),
  });
}

function measureFactories(floorConfiguration: FloorConfiguration, floorSnapshot: FloorSnapshot): MeasuredFactory[] {
  const formedFactories = formFactories(floorConfiguration, lineTree(linesWithFloor(floorConfiguration, floorSnapshot)));
  const factoryPairs = linkedFactoryPairs(formedFactories);
  return formedFactories.map((formedFactory) => {
    const trackCount = factoryPairs.filter((factoryPair) => factoryPair.includes(formedFactory)).length;
    return measureFactory(formedFactory, { orePatches: floorSnapshot.ore_patches, trackCount });
  });
}

/** A factory laid out, with all it holds; a factory of rows has no groups, a factory of columns no ore. */
type LaidFactory = { factoryLayout: FactoryLayout } & RowFactoryContentLayout & Pick<ColumnFactoryContentLayout, "groupLayouts">;

function layFactory(measuredFactory: MeasuredFactory, topLeftPoint: Point): LaidFactory {
  const { factoryKey, size } = measuredFactory;
  const rect = { x: topLeftPoint.x, y: topLeftPoint.y, w: size.width, h: size.height };
  if (measuredFactory.kind === "rows") {
    const { lineKeys } = measuredFactory.formedRowFactory;
    return { factoryLayout: { factoryKey, name: factoryKey, rect, lineKeys }, ...layRowFactory(measuredFactory, topLeftPoint), groupLayouts: [] };
  }
  const { lineKeys } = measuredFactory.formedColumnFactory;
  const { lineLayouts, groupLayouts } = layColumnFactory(measuredFactory, topLeftPoint);
  return {
    factoryLayout: { factoryKey, name: factoryKey, rect, lineKeys },
    // Nothing feeds a line shipping by train.
    fedLineLayouts: lineLayouts.map((lineLayout) => ({ lineLayout, mergingLayout: null })),
    oreLayouts: [],
    groupLayouts,
  };
}

/** Everything laid out, factory by factory, and the tracks between them. */
interface FloorParts {
  laidFactories: LaidFactory[];
  trackLayouts: TrackLayout[];
  stationPlatformLayouts: StationPlatformLayout[];
}

function joinFactories({ laidFactories, trackLayouts, stationPlatformLayouts }: FloorParts): FloorLayout {
  const factoryLayouts = laidFactories.map(({ factoryLayout }) => factoryLayout);
  const fedLineLayouts: FedLineLayout[] = laidFactories.flatMap((laidFactory) => laidFactory.fedLineLayouts);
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
    columns: lineLayouts.flatMap(({ columnLayout }) => columnLayout ?? []),
    groups: laidFactories.flatMap(({ groupLayouts }) => groupLayouts),
    storages: lineLayouts.flatMap(({ storageLayout }) => storageLayout ?? []),
    spills: lineLayouts.flatMap(({ spillLayout }) => spillLayout ?? []),
    parkedTanks: lineLayouts.flatMap(({ parkedTankLayouts }) => parkedTankLayouts),
    ores: laidFactories.flatMap(({ oreLayouts }) => oreLayouts),
    factories: factoryLayouts,
    tracks: trackLayouts,
    stationPlatforms: stationPlatformLayouts,
    bounds: groundBounds(factoryLayouts, trackLayouts),
  };
}

/** The smallest rectangle around the factories and the ground of the tracks. */
function groundBounds(factoryLayouts: FactoryLayout[], trackLayouts: TrackLayout[]): Rect {
  const groundRects = [
    ...factoryLayouts.map(({ rect }) => rect),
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
