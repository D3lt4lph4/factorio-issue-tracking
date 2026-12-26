// Turns the configuration and a floor snapshot into positions on the tile grid: measures the factories, places them, and joins all they hold.
// Pure TypeScript: no drawing library, no Vue, no fetching.
import type { FloorConfiguration } from "../../api/generated/FloorConfiguration";
import type { FloorSnapshot } from "../../api/generated/FloorSnapshot";
import type { OrePatch } from "../../api/generated/OrePatch";
import { type ColumnFactoryContentLayout, type GroupLayout, layColumnFactory } from "./factory/columnFactoryLayout";
import { type FormedColumnFactory, type FormedFactory, type FormedRowFactory, formFactories } from "./factory/factoryFormation";
import { FactoryKind } from "./factory/FactoryKind";
import { type FactoryLayout, type MeasuredFactory, measureFactory } from "./factory/factoryLayout";
import { layRowFactory, type RowFactoryContentLayout } from "./factory/rowFactoryLayout";
import type { BeltJunctionLayout, FedLineLayout, MergerLayout, MergingLayout } from "./feederLayout";
import { RAIL_WIDTH } from "./floorMeasures";
import type { Point, Rect } from "./geometry";
import type {
  BeltLayout,
  ChestLayout,
  ColumnLayout,
  LineLayout,
  LineNameLayout,
  ParkedTankLayout,
  RowLayout,
  SiloLayout,
  SpillLayout,
  StationLayout,
  StorageLayout,
  WorkItemLayout,
} from "./line/lineLayout";
import { lineTree } from "./lineTree";
import { linesWithFloor } from "./lineWithFloor";
import type { OreLayout } from "./oreLayout";
import { type LaidTracks, layTracks } from "./track/laidTracks";
import { linkedFactoryPairs } from "./track/linkedFactoryPairs";
import { routeTracks } from "./track/routeChoice";
import { layYardPlatforms, type YardPlatformLayout, type TrackLayout } from "./track/trackLayout";
import { factoryTopLeftPoint } from "./zone/zoneGrid";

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
  workItems: WorkItemLayout[];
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
  yardPlatforms: YardPlatformLayout[];
  /** The ground everything stands on, the factories and the tracks; it may start left of or above the factories. */
  bounds: Rect;
}

/** The factories stand in their zones, linked into one chain by closed tracks. */
export function layoutFloor(floorConfiguration: FloorConfiguration, floorSnapshot: FloorSnapshot): FloorLayout {
  const formedFactories: FormedFactory[] = formFactories(floorConfiguration, lineTree(linesWithFloor(floorConfiguration, floorSnapshot)));
  const linkedFactoryKeyPairs: [string, string][] = linkedFactoryPairs(formedFactories).map(([factory, nextFactory]: [FormedFactory, FormedFactory]): [string, string] => [factory.factoryKey, nextFactory.factoryKey]);
  const measuredFactories: MeasuredFactory[] = measureFactories(formedFactories, { linkedFactoryKeyPairs, orePatches: floorSnapshot.ore_patches });
  const { zoneGrid, trackLayouts }: LaidTracks = layTracks(routeTracks(measuredFactories, linkedFactoryKeyPairs), measuredFactories);
  return joinFactories({
    laidFactories: measuredFactories.map((measuredFactory: MeasuredFactory) => layFactory(measuredFactory, factoryTopLeftPoint(measuredFactory.zone, zoneGrid))),
    trackLayouts,
    yardPlatformLayouts: measuredFactories.flatMap((measuredFactory: MeasuredFactory) => layYardPlatforms(measuredFactory, zoneGrid)),
  });
}

/** A factory takes room for one track per pair of linked factories it is in. */
function measureFactories(
  formedFactories: FormedFactory[],
  { linkedFactoryKeyPairs, orePatches }: { linkedFactoryKeyPairs: [string, string][]; orePatches: OrePatch[] },
): MeasuredFactory[] {
  return formedFactories.map((formedFactory: FormedFactory) => {
    const trackCount: number = linkedFactoryKeyPairs.filter((linkedFactoryKeys: [string, string]) => linkedFactoryKeys.includes(formedFactory.factoryKey)).length;
    return measureFactory(formedFactory, { orePatches, trackCount });
  });
}

/** A factory laid out, with all it holds; a factory of rows has no groups, a factory of columns no ore. */
type LaidFactory = { factoryLayout: FactoryLayout } & RowFactoryContentLayout & Pick<ColumnFactoryContentLayout, "groupLayouts">;

function layFactory(measuredFactory: MeasuredFactory, topLeftPoint: Point): LaidFactory {
  const { factoryKey, size }: MeasuredFactory = measuredFactory;
  const rect: Rect = { x: topLeftPoint.x, y: topLeftPoint.y, w: size.width, h: size.height };
  if (measuredFactory.kind === FactoryKind.Rows) {
    const { lineKeys }: FormedRowFactory = measuredFactory.formedRowFactory;
    return { factoryLayout: { factoryKey, name: factoryKey, rect, lineKeys }, ...layRowFactory(measuredFactory, topLeftPoint), groupLayouts: [] };
  }
  const { lineKeys }: FormedColumnFactory = measuredFactory.formedColumnFactory;
  const { lineLayouts, groupLayouts }: ColumnFactoryContentLayout = layColumnFactory(measuredFactory, topLeftPoint);
  return {
    factoryLayout: { factoryKey, name: factoryKey, rect, lineKeys },
    // Nothing feeds a column.
    fedLineLayouts: lineLayouts.map((lineLayout: LineLayout) => ({ lineLayout, mergingLayout: null })),
    oreLayouts: [],
    groupLayouts,
  };
}

/** Everything laid out, factory by factory, and the tracks between them. */
interface FloorParts {
  laidFactories: LaidFactory[];
  trackLayouts: TrackLayout[];
  yardPlatformLayouts: YardPlatformLayout[];
}

function joinFactories({ laidFactories, trackLayouts, yardPlatformLayouts }: FloorParts): FloorLayout {
  const factoryLayouts: FactoryLayout[] = laidFactories.map(({ factoryLayout }: LaidFactory) => factoryLayout);
  const fedLineLayouts: FedLineLayout[] = laidFactories.flatMap((laidFactory: LaidFactory) => laidFactory.fedLineLayouts);
  const lineLayouts: LineLayout[] = fedLineLayouts.map(({ lineLayout }: FedLineLayout) => lineLayout);
  const mergingLayouts: MergingLayout[] = fedLineLayouts.flatMap(({ mergingLayout }: FedLineLayout) => mergingLayout ?? []);
  return {
    width: Math.max(...factoryLayouts.map(({ rect }: FactoryLayout) => rect.x + rect.w)),
    height: Math.max(...factoryLayouts.map(({ rect }: FactoryLayout) => rect.y + rect.h)),
    lineNames: lineLayouts.map(({ lineNameLayout }: LineLayout) => lineNameLayout),
    rows: lineLayouts.flatMap(({ rowLayout }: LineLayout) => rowLayout ?? []),
    // The belts collecting into a line come right before its own.
    belts: fedLineLayouts.flatMap(({ lineLayout, mergingLayout }: FedLineLayout) => [...(mergingLayout ? mergingLayout.collectingBeltLayouts : []), ...lineLayout.beltLayouts]),
    junctions: mergingLayouts.flatMap(({ beltJunctionLayouts }: MergingLayout) => beltJunctionLayouts),
    stations: lineLayouts.flatMap(({ stationLayouts }: LineLayout) => stationLayouts),
    workItems: lineLayouts.flatMap(({ workItemLayouts }: LineLayout) => workItemLayouts),
    mergers: mergingLayouts.map(({ mergerLayout }: MergingLayout) => mergerLayout),
    chests: lineLayouts.flatMap(({ chestLayouts }: LineLayout) => chestLayouts),
    silos: lineLayouts.map(({ siloLayout }: LineLayout) => siloLayout),
    columns: lineLayouts.flatMap(({ columnLayout }: LineLayout) => columnLayout ?? []),
    groups: laidFactories.flatMap(({ groupLayouts }: LaidFactory) => groupLayouts),
    storages: lineLayouts.flatMap(({ storageLayout }: LineLayout) => storageLayout ?? []),
    spills: lineLayouts.flatMap(({ spillLayout }: LineLayout) => spillLayout ?? []),
    parkedTanks: lineLayouts.flatMap(({ parkedTankLayouts }: LineLayout) => parkedTankLayouts),
    ores: laidFactories.flatMap(({ oreLayouts }: LaidFactory) => oreLayouts),
    factories: factoryLayouts,
    tracks: trackLayouts,
    yardPlatforms: yardPlatformLayouts,
    bounds: groundBounds(factoryLayouts, trackLayouts),
  };
}

/** The smallest rectangle around the factories and the ground of the tracks. */
function groundBounds(factoryLayouts: FactoryLayout[], trackLayouts: TrackLayout[]): Rect {
  const groundRects: Rect[] = [
    ...factoryLayouts.map(({ rect }: FactoryLayout) => rect),
    ...trackLayouts.flatMap(({ corners }: TrackLayout) =>
      corners.map(({ x, y }: Point) => ({ x: x - RAIL_WIDTH / 2, y: y - RAIL_WIDTH / 2, w: RAIL_WIDTH, h: RAIL_WIDTH })),
    ),
  ];
  const leftX: number = Math.min(...groundRects.map(({ x }: Rect) => x));
  const topY: number = Math.min(...groundRects.map(({ y }: Rect) => y));
  const rightX: number = Math.max(...groundRects.map(({ x, w }: Rect) => x + w));
  const bottomY: number = Math.max(...groundRects.map(({ y, h }: Rect) => y + h));
  return { x: leftX, y: topY, w: rightX - leftX, h: bottomY - topY };
}
