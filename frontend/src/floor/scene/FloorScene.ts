// The drawn floor: a Pixi application that assembles tiles, the turrets and biters around them, belts, junctions, mergers, exit chests, rocket silos, storage tanks, spilled items, ore patches, machines, arms and items from a floor layout,
// animates them on one ticker, runs the items' travels, switches between the detailed and simplified floor with the zoom, and reports taps and hovers.
// It draws; it must not fetch data or hold the selection or filters (it is told them), nor decide which items travel (it is given a plan).
import type { Silo } from "../../api/generated/Silo";
import { Application, Container, type Ticker } from "pixi.js";
import { Shipping } from "../../api/servedList/Shipping";
import type { FilteredWorkItem } from "../dimming";
import { BeltJunctionKind } from "../layout/BeltJunctionKind";
import { detailLevel, settledPixelsPerTile } from "../layout/detailLevel";
import type { FactoryLayout } from "../layout/factory/factoryLayout";
import { FloorHitKind } from "../layout/FloorHitKind";
import type { FloorLayout } from "../layout/floorLayout";
import { COLUMN_NAME_AFTER_LEFT_EDGE } from "../layout/floorMeasures";
import type { ColumnLayout, LineNameLayout, ParkedTankLayout, RowLayout, SiloLayout, SpillLayout, StationLayout, StorageLayout, WorkItemLayout, BeltLayout, ChestLayout } from "../layout/line/lineLayout";
import { type FloorHit, hitTest } from "../layout/hitTest";
import { factoryFrame, initialFrame, wholeFrame } from "../layout/initialFrame";
import type { Point, Rect, Size } from "../layout/geometry";
import type { OreLayout } from "../layout/oreLayout";
import type { ReloadPlan, Travel } from "../travel/travelPlan";
import { Arm } from "./Arm";
import { Belt, type BeltTextures, createBeltTextures } from "./Belt";
import { BeltCorner } from "./BeltCorner";
import { BeltTee } from "./BeltTee";
import { type Box, Camera } from "./Camera";
import { Chest } from "./Chest";
import { Defence, DEFENCE_APRON_WIDTH } from "./Defence";
import { DetailLevel } from "./DetailLevel";
import { FloorTiles } from "./FloorTiles";
import { floorColour, TILE } from "./floorPalette";
import { type GateSpot, gateSpots, wallWidthBeforeNorthGates } from "./gates";
import { ShownAreaKind } from "./ShownAreaKind";
import { createWorkItemTextures, destroyWorkItemTextures, WorkItem, type WorkItemTextures } from "./WorkItem";
import { WorkItemTooltip } from "./WorkItemTooltip";
import { WorkItemTravel } from "./WorkItemTravel";
import { LineName } from "./LineName";
import { Machine } from "./Machine";
import { Merger } from "./Merger";
import { OrePatch } from "./OrePatch";
import { Railway } from "./Railway";
import { reuseByKey } from "./reuseByKey";
import { RocketSilo } from "./RocketSilo";
import { ParkedTank } from "./ParkedTank";
import { Spill } from "./Spill";
import { StationBlock } from "./StationBlock";
import { StorageTank } from "./StorageTank";
import { MILLISECONDS_PER_SECOND } from "./timeUnits";
import { TrainPlatform } from "./TrainPlatform";
import type { BeltJunctionLayout, MergerLayout } from "../layout/feederLayout";
import type { GroupLayout } from "../layout/factory/columnFactoryLayout";

/** What is selected on the floor: a station (and maybe one of its items), a storage, a silo, spilled items or an ore patch; the same shape as a tap's hit. */
export type FloorSelection = FloorHit;

/** What shows an outline under the pointer. */
type Hoverable = Machine | StorageTank | RocketSilo | TrainPlatform | Spill | ParkedTank | OrePatch;

/** Screen pixels around a tap that still reach a target, so small items stay tappable by a finger. */
const TOUCH_REACH: number = 14;
const MOUSE_REACH: number = 4;
const SMALL_NAME_SIZE: number = 15;
const LARGE_NAME_SIZE: number = 30;
const GROUP_NAME_SIZE: number = 22;

/** The farthest a tap reaches around itself, however far out the zoom is. In tiles. */
const MAX_TAP_REACH: number = 0.6;
/** From this level of detail on, the work items answer to taps and to the pointer. */
const WORK_ITEMS_ANSWER_FROM_DETAIL_LEVEL: number = 0.5;

/** Room for the names, in tiles. */
const ROOM_WIDTH_BESIDE_GROUP_NAME: number = 0.8;
const FACTORY_NAME_HEIGHT_ABOVE_WALL: number = 1;
const ROOM_WIDTH_BESIDE_ROW_NAME: number = 0.6;
const NAME_MAX_WIDTH_WITHOUT_ROW: number = 8;

/** Kept free around a shown area, on each side, in CSS pixels. */
const SHOWN_AREA_PADDING: number = 12;
const MIN_CANVAS_SIZE: number = 1;
/** The user can zoom out until the whole floor takes this share of the view. */
const WHOLE_FLOOR_MIN_SHARE_OF_VIEW: number = 0.35;
/** What is shown above and below a revealed place along with it, in tiles. */
const REVEALED_HEIGHT_ABOVE: number = 1;
const REVEALED_HEIGHT_BELOW: number = 0.5;
/** From the top of a station to the point of it that scripted checks aim at, in tiles. */
const STATION_CHECK_POINT_OFFSET_Y: number = 0.4;

/** The smoothed work per frame is mostly what it was, plus a little of the last frame's. */
const PREVIOUS_WORK_SHARE: number = 0.95;
const LAST_FRAME_WORK_SHARE: number = 0.05;

const stationKey = (stationLayout: { lineKey: string; step: { label: string } }): string => `${stationLayout.lineKey}|${stationLayout.step.label}`;

/** The host the floor is drawn in, and what it tells the page and asks of it. */
interface FloorSceneSetup {
  host: HTMLElement;
  onSelect: (floorHit: FloorHit | null) => void;
  /** How much of the top of the view the page covers with the buttons that move it, in CSS pixels; they may wrap onto more rows when the view narrows. */
  coveredTopHeight: () => number;
}

/** What the view can be asked to show whole: what it opens on, the floor with its tracks, or one factory. */
type ShownArea = { kind: typeof ShownAreaKind.Opening } | { kind: typeof ShownAreaKind.WholeFloor } | { kind: typeof ShownAreaKind.Factory; factoryKey: string };

/** Only a column ships by train. */
function columnOfPlatform({ lineKey }: SiloLayout, columnLayouts: Map<string, ColumnLayout>): ColumnLayout {
  const columnLayout: ColumnLayout | undefined = columnLayouts.get(lineKey);
  if (!columnLayout) {
    throw new Error(`Drawing the train platform of the line ${lineKey}: the layout holds no column of this line.`);
  }
  return columnLayout;
}

export class FloorScene {
  private readonly world: Container = new Container();
  private readonly tilesLayer: Container = new Container();
  private readonly defenceLayer: Container = new Container();
  private readonly railLayer: Container = new Container();
  private readonly beltLayer: Container = new Container();
  private readonly chestLayer: Container = new Container();
  private readonly machineLayer: Container = new Container();
  private readonly workItemLayer: Container = new Container();
  private readonly armLayer: Container = new Container();
  private readonly nameLayer: Container = new Container();
  private readonly travelLayer: Container = new Container();
  private readonly simplifiedLayer: Container = new Container();
  private readonly camera: Camera;
  private readonly beltTextures: BeltTextures;
  private readonly workItemTextures: WorkItemTextures;
  private readonly workItemTravel: WorkItemTravel;
  private readonly detailLevel: DetailLevel;
  private readonly workItemTooltip: WorkItemTooltip = new WorkItemTooltip();
  private readonly resizeObserver: ResizeObserver;
  private readonly reducedMotion: MediaQueryList = window.matchMedia("(prefers-reduced-motion: reduce)");
  private readonly onMotionChange = (): void => this.settle();
  private floorLayout: FloorLayout | null = null;
  private floorTiles: FloorTiles | null = null;
  private defence: Defence | null = null;
  private belts: Map<string, Belt> = new Map();
  private beltCorners: Map<string, BeltCorner> = new Map();
  private beltTees: Map<string, BeltTee> = new Map();
  private mergers: Map<string, Merger> = new Map();
  private chests: Map<string, Chest> = new Map();
  private silos: Map<string, RocketSilo | TrainPlatform> = new Map();
  private railway: Railway | null = null;
  private groupNames: Map<string, LineName> = new Map();
  private factoryNames: Map<string, LineName> = new Map();
  private spills: Map<string, Spill> = new Map();
  private parkedTanks: Map<string, ParkedTank> = new Map();
  private orePatches: Map<string, OrePatch> = new Map();
  private storageTanks: Map<string, StorageTank> = new Map();
  private machines: Map<string, Machine> = new Map();
  private arms: Map<string, Arm> = new Map();
  private stationBlocks: Map<string, StationBlock> = new Map();
  private smallLineNames: Map<string, LineName> = new Map();
  private largeLineNames: Map<string, LineName> = new Map();
  private drawnWorkItems: Map<number, WorkItem> = new Map();
  private readonly spareWorkItems: WorkItem[] = [];
  /** Flat lists of what moves, rebuilt on each reload so the ticker walks arrays without allocating. */
  private beltList: Belt[] = [];
  private beltCornerList: BeltCorner[] = [];
  private mergerList: Merger[] = [];
  private machineList: Machine[] = [];
  private armList: Arm[] = [];
  private storageTankList: StorageTank[] = [];
  private viewSize: Size;
  private lastShownArea: ShownArea = { kind: ShownAreaKind.Opening };
  private floorSelection: FloorSelection | null = null;
  private dimmed: (workItem: FilteredWorkItem) => boolean = (): boolean => false;
  private matchedWorkItemCountOf: (workItems: FilteredWorkItem[]) => number | null = (): number | null => null;
  private matchedLoadingWorkItemCountOf: (silo: Silo) => number | null = (): number | null => null;
  private releasedWorkItemCount: number | null = null;
  private currentHoverable: Hoverable | null = null;
  private seconds: number = 0;
  /** Milliseconds spent in the ticker's work per frame, smoothed; for the stress measurement. */
  private workMs: number = 0;
  private frameCount: number = 0;
  private readonly host: HTMLElement;
  private readonly onSelect: FloorSceneSetup["onSelect"];
  private readonly coveredTopHeight: FloorSceneSetup["coveredTopHeight"];

  private constructor(
    private readonly app: Application,
    { host, onSelect, coveredTopHeight }: FloorSceneSetup,
  ) {
    this.host = host;
    this.onSelect = onSelect;
    this.coveredTopHeight = coveredTopHeight;
    this.viewSize = { width: host.clientWidth, height: host.clientHeight };
    this.beltTextures = createBeltTextures(app.renderer);
    this.workItemTextures = createWorkItemTextures(app.renderer);
    this.world.addChild(
      this.tilesLayer,
      this.railLayer,
      this.defenceLayer,
      this.beltLayer,
      this.chestLayer,
      this.machineLayer,
      this.workItemLayer,
      this.armLayer,
      this.nameLayer,
      this.travelLayer,
      this.simplifiedLayer,
    );
    app.stage.addChild(this.world, this.workItemTooltip);
    this.detailLevel = new DetailLevel([this.machineLayer, this.workItemLayer, this.armLayer, this.nameLayer, this.travelLayer], [this.simplifiedLayer]);
    this.workItemTravel = new WorkItemTravel(
      this.travelLayer,
      (drawnWorkItem: WorkItem): void => {
        this.workItemLayer.addChild(drawnWorkItem);
        drawnWorkItem.place();
      },
      (drawnWorkItem: WorkItem): void => this.putAway(drawnWorkItem),
    );
    this.camera = new Camera({
      world: this.world,
      element: app.canvas,
      onTap: (screenPoint: Point, pointerType: string): void => this.tap(screenPoint, pointerType),
      onHover: (screenPoint: Point | null): void => this.hover(screenPoint),
      onInteract: (): void => {
        this.workItemTravel.finishAll();
        this.workItemTooltip.hide();
      },
    });
    app.ticker.add((ticker: Ticker): void => this.animate(ticker.deltaMS));
    this.reducedMotion.addEventListener("change", this.onMotionChange);
    this.resizeObserver = new ResizeObserver((): void => this.resize());
    this.resizeObserver.observe(host);
  }

  static async create(floorSceneSetup: FloorSceneSetup): Promise<FloorScene> {
    const { host }: FloorSceneSetup = floorSceneSetup;
    const app: Application = new Application();
    await app.init({
      width: Math.max(MIN_CANVAS_SIZE, host.clientWidth),
      height: Math.max(MIN_CANVAS_SIZE, host.clientHeight),
      background: floorColour.ground,
      antialias: true,
      autoDensity: true,
      resolution: window.devicePixelRatio || 1,
      preference: "webgl",
    });
    app.canvas.style.display = "block";
    app.canvas.style.touchAction = "none";
    host.appendChild(app.canvas);
    return new FloorScene(app, floorSceneSetup);
  }

  private get motion(): boolean {
    return !this.reducedMotion.matches;
  }

  private animate(deltaMs: number): void {
    const startedMs: number = performance.now();
    this.camera.advance(deltaMs);
    this.applyZoom();
    if (this.motion) {
      this.advanceMotion(deltaMs);
    }
    this.workMs = this.workMs * PREVIOUS_WORK_SHARE + (performance.now() - startedMs) * LAST_FRAME_WORK_SHARE;
    this.frameCount += 1;
  }

  /** What follows the zoom: the level of detail, the storage tanks' texts and the tooltip. */
  private applyZoom(): void {
    this.detailLevel.apply(this.camera.scale * TILE);
    for (let index: number = 0; index < this.storageTankList.length; index += 1) {
      this.storageTankList[index]!.setDetail(this.detailLevel.current);
    }
    if (this.workItemTooltip.visible && this.detailLevel.current < WORK_ITEMS_ANSWER_FROM_DETAIL_LEVEL) {
      this.workItemTooltip.hide();
    }
  }

  private advanceMotion(deltaMs: number): void {
    this.seconds += deltaMs / MILLISECONDS_PER_SECOND;
    const seconds: number = this.seconds;
    for (let index: number = 0; index < this.beltList.length; index += 1) {
      this.beltList[index]!.advance(deltaMs);
    }
    for (let index: number = 0; index < this.beltCornerList.length; index += 1) {
      this.beltCornerList[index]!.advance(deltaMs);
    }
    for (let index: number = 0; index < this.mergerList.length; index += 1) {
      this.mergerList[index]!.advance(deltaMs);
    }
    for (let index: number = 0; index < this.machineList.length; index += 1) {
      this.machineList[index]!.animate(deltaMs, seconds);
    }
    for (let index: number = 0; index < this.armList.length; index += 1) {
      this.armList[index]!.animate(seconds);
    }
    for (let index: number = 0; index < this.storageTankList.length; index += 1) {
      this.storageTankList[index]!.animate(deltaMs);
    }
    if (this.railway) {
      this.railway.animate(seconds);
      this.defence?.setGates(this.railway.gateOpenings());
    }
    this.workItemTravel.advance(deltaMs);
    this.defence?.advance(deltaMs);
  }

  /** Motion was turned off: finish travels, stop machines and arms where they rest. */
  private settle(): void {
    if (this.motion) {
      return;
    }
    this.workItemTravel.finishAll();
    this.defence?.rest();
    for (const machine of this.machineList) {
      machine.rest();
    }
    for (const arm of this.armList) {
      arm.rest();
    }
    for (const storageTank of this.storageTankList) {
      storageTank.rest();
    }
    this.railway?.rest();
    this.defence?.setGates([]);
  }

  private resize(): void {
    const width: number = this.host.clientWidth;
    const height: number = this.host.clientHeight;
    if (width === 0 || height === 0 || (width === this.viewSize.width && height === this.viewSize.height)) {
      return;
    }
    this.app.renderer.resize(width, height);
    const previousViewSize: Size = this.viewSize;
    this.viewSize = { width, height };
    if (this.camera.fitted) {
      this.showWholeArea(this.lastShownArea);
    } else {
      this.camera.resized(previousViewSize, this.viewSize);
    }
  }

  private worldPoint(screenPoint: Point): Point {
    const worldPoint: Point = this.camera.screenToWorld(screenPoint);
    return { x: worldPoint.x / TILE, y: worldPoint.y / TILE };
  }

  private tap(screenPoint: Point, pointerType: string): void {
    if (!this.floorLayout) {
      return;
    }
    const reach: number = (pointerType === "mouse" ? MOUSE_REACH : TOUCH_REACH) / this.camera.scale / TILE;
    this.onSelect(
      hitTest(this.floorLayout, this.worldPoint(screenPoint), {
        tolerance: Math.min(reach, MAX_TAP_REACH),
        withWorkItems: this.detailLevel.current >= WORK_ITEMS_ANSWER_FROM_DETAIL_LEVEL,
      }),
    );
  }

  private hover(screenPoint: Point | null): void {
    const floorHit: FloorHit | null = screenPoint ? this.floorHitUnderMouse(screenPoint) : null;
    this.moveHoverOutline((floorHit ? this.hoverableFor(floorHit) : undefined) ?? null);
    this.showTooltipFor(floorHit, screenPoint);
    this.app.canvas.style.cursor = floorHit ? "pointer" : "";
  }

  private floorHitUnderMouse(screenPoint: Point): FloorHit | null {
    if (!this.floorLayout) {
      return null;
    }
    const withWorkItems: boolean = this.detailLevel.current >= WORK_ITEMS_ANSWER_FROM_DETAIL_LEVEL;
    return hitTest(this.floorLayout, this.worldPoint(screenPoint), { tolerance: MOUSE_REACH / this.camera.scale / TILE, withWorkItems });
  }

  private moveHoverOutline(nextHoverable: Hoverable | null): void {
    if (nextHoverable !== this.currentHoverable) {
      this.currentHoverable?.setHovered(false);
      nextHoverable?.setHovered(true);
      this.currentHoverable = nextHoverable;
    }
  }

  private showTooltipFor(floorHit: FloorHit | null, screenPoint: Point | null): void {
    const drawnWorkItem: WorkItem | undefined = floorHit?.kind === FloorHitKind.Station && floorHit.workItemId !== null ? this.drawnWorkItems.get(floorHit.workItemId) : undefined;
    if (screenPoint && drawnWorkItem) {
      this.workItemTooltip.show(drawnWorkItem.workItemLayout.workItem, screenPoint, this.viewSize);
    } else {
      this.workItemTooltip.hide();
    }
  }

  /**
   * Replaces what is drawn, reusing what can be reused; frames the view the first time.
   * `reloadPlan` says which items travel (the first-load slide, or the trips after a reload).
   */
  show(floorLayout: FloorLayout, reloadPlan: ReloadPlan): void {
    const isFirstDrawing: boolean = this.floorLayout === null;
    this.floorLayout = floorLayout;
    this.workItemTravel.finishAll();
    const columnLayouts: Map<string, ColumnLayout> = new Map(floorLayout.columns.map((column: ColumnLayout): [string, ColumnLayout] => [column.lineKey, column]));

    // What is on one layer is stacked in the order it is first shown here.
    this.showTiles(floorLayout);
    this.showDefence(floorLayout);
    this.showBelts(floorLayout);
    this.showExitChests(floorLayout);
    this.showSilos(floorLayout, columnLayouts);
    this.showRailway(floorLayout);
    this.showSpills(floorLayout);
    this.showParkedTanks(floorLayout);
    this.showOrePatches(floorLayout);
    this.showStorageTanks(floorLayout, columnLayouts);
    this.showStations(floorLayout, columnLayouts);
    this.showGroupNames(floorLayout);
    this.showFactoryNames(floorLayout);
    this.showLineNames(floorLayout, columnLayouts);

    this.listMovingParts();
    this.forgetRemovedHoverable();
    this.workItemTooltip.hide();
    this.showWorkItems(floorLayout, reloadPlan);
    this.applySelection();
    this.applyDimming();
    this.applyReleasedCount();
    if (!this.motion) {
      this.settle();
    }
    if (isFirstDrawing) {
      this.showWholeArea({ kind: ShownAreaKind.Opening });
    }
  }

  private showTiles(floorLayout: FloorLayout): void {
    if (this.floorTiles) {
      this.floorTiles.update(floorLayout);
    } else {
      this.floorTiles = new FloorTiles(this.app.renderer, floorLayout);
      this.tilesLayer.addChild(this.floorTiles);
    }
  }

  private showDefence(floorLayout: FloorLayout): void {
    if (this.defence) {
      this.defence.update(floorLayout);
    } else {
      this.defence = this.defenceLayer.addChild(new Defence(floorLayout));
    }
  }

  /** The belts, their junctions and the mergers. */
  private showBelts(floorLayout: FloorLayout): void {
    this.belts = reuseByKey({
      existingDrawings: this.belts,
      layouts: floorLayout.belts,
      keyOf: (belt: BeltLayout): string => `${belt.lineKey}|${belt.stepLabel ?? belt.flow}`,
      create: (belt: BeltLayout): Belt => this.beltLayer.addChild(new Belt(belt, this.beltTextures)),
      update: (drawn: Belt, belt: BeltLayout): void => drawn.update(belt),
    });
    const junctionKey = (junction: { lineKey: string; rect: Rect }): string => `${junction.lineKey}|${junction.rect.y}`;
    this.beltCorners = reuseByKey({
      existingDrawings: this.beltCorners,
      layouts: floorLayout.junctions.filter((junction: BeltJunctionLayout): boolean => junction.kind === BeltJunctionKind.Corner),
      keyOf: junctionKey,
      create: (junction: BeltJunctionLayout): BeltCorner => this.beltLayer.addChild(new BeltCorner(junction)),
      update: (drawn: BeltCorner, junction: BeltJunctionLayout): void => drawn.update(junction),
    });
    this.beltTees = reuseByKey({
      existingDrawings: this.beltTees,
      layouts: floorLayout.junctions.filter((junction: BeltJunctionLayout): boolean => junction.kind === BeltJunctionKind.Tee),
      keyOf: junctionKey,
      create: (junction: BeltJunctionLayout): BeltTee => this.beltLayer.addChild(new BeltTee(junction)),
      update: (drawn: BeltTee, junction: BeltJunctionLayout): void => drawn.update(junction),
    });
    this.mergers = reuseByKey({
      existingDrawings: this.mergers,
      layouts: floorLayout.mergers,
      keyOf: (merger: MergerLayout): string => merger.intoLineKey,
      create: (merger: MergerLayout): Merger => this.beltLayer.addChild(new Merger(merger)),
      update: (drawn: Merger, merger: MergerLayout): void => drawn.update(merger),
    });
  }

  private showExitChests(floorLayout: FloorLayout): void {
    this.chests = reuseByKey({
      existingDrawings: this.chests,
      layouts: floorLayout.chests,
      keyOf: (chest: ChestLayout): string => `${chest.lineKey}|${chest.exitLabel}`,
      create: (chest: ChestLayout): Chest => this.chestLayer.addChild(new Chest(chest)),
      update: (drawn: Chest, chest: ChestLayout): void => drawn.update(chest),
    });
  }

  /** The rocket silos and the train platforms. */
  private showSilos(floorLayout: FloorLayout, columnLayouts: Map<string, ColumnLayout>): void {
    this.silos = reuseByKey({
      existingDrawings: this.silos,
      layouts: floorLayout.silos,
      keyOf: (siloLayout: SiloLayout): string => `${siloLayout.lineKey}|${siloLayout.vehicle}`,
      create: (siloLayout: SiloLayout): RocketSilo | TrainPlatform => this.chestLayer.addChild(siloLayout.vehicle === Shipping.Train ? new TrainPlatform(siloLayout, columnOfPlatform(siloLayout, columnLayouts)) : new RocketSilo(siloLayout, columnLayouts.get(siloLayout.lineKey) ?? null)),
      update: (drawn: RocketSilo | TrainPlatform, siloLayout: SiloLayout): void => {
        if (drawn instanceof TrainPlatform) {
          drawn.update(siloLayout, columnOfPlatform(siloLayout, columnLayouts));
        } else {
          drawn.update(siloLayout, columnLayouts.get(siloLayout.lineKey) ?? null);
        }
      },
    });
  }

  private showRailway(floorLayout: FloorLayout): void {
    if (floorLayout.tracks.length === 0) {
      this.railway?.destroy({ children: true });
      this.railway = null;
    } else if (this.railway) {
      this.railway.update(floorLayout);
    } else {
      this.railway = this.railLayer.addChild(new Railway(floorLayout));
    }
  }

  private showSpills(floorLayout: FloorLayout): void {
    this.spills = reuseByKey({
      existingDrawings: this.spills,
      layouts: floorLayout.spills,
      keyOf: (spill: SpillLayout): string => spill.lineKey,
      create: (spill: SpillLayout): Spill => this.chestLayer.addChild(new Spill(spill)),
      update: (drawn: Spill, spill: SpillLayout): void => drawn.update(spill),
    });
  }

  private showParkedTanks(floorLayout: FloorLayout): void {
    this.parkedTanks = reuseByKey({
      existingDrawings: this.parkedTanks,
      layouts: floorLayout.parkedTanks,
      keyOf: (tank: ParkedTankLayout): string => `${tank.lineKey}|${tank.label}`,
      create: (tank: ParkedTankLayout): ParkedTank => this.chestLayer.addChild(new ParkedTank(tank)),
      update: (drawn: ParkedTank, tank: ParkedTankLayout): void => drawn.update(tank),
    });
  }

  private showOrePatches(floorLayout: FloorLayout): void {
    this.orePatches = reuseByKey({
      existingDrawings: this.orePatches,
      layouts: floorLayout.ores,
      keyOf: (ore: OreLayout): string => ore.patch.name,
      create: (ore: OreLayout): OrePatch => this.chestLayer.addChild(new OrePatch(ore)),
      update: (drawn: OrePatch, ore: OreLayout): void => drawn.update(ore),
    });
  }

  private showStorageTanks(floorLayout: FloorLayout, columnLayouts: Map<string, ColumnLayout>): void {
    this.storageTanks = reuseByKey({
      existingDrawings: this.storageTanks,
      layouts: floorLayout.storages,
      keyOf: (storage: StorageLayout): string => storage.lineKey,
      create: (storage: StorageLayout): StorageTank => this.chestLayer.addChild(new StorageTank(storage, columnLayouts.get(storage.lineKey) ?? null)),
      update: (drawn: StorageTank, storage: StorageLayout): void => drawn.update(storage, columnLayouts.get(storage.lineKey) ?? null),
    });
  }

  /** Each station's machine and loader arm, and the block shown in its place when zoomed out. */
  private showStations(floorLayout: FloorLayout, columnLayouts: Map<string, ColumnLayout>): void {
    this.machines = reuseByKey({
      existingDrawings: this.machines,
      layouts: floorLayout.stations,
      keyOf: stationKey,
      create: (station: StationLayout): Machine => this.machineLayer.addChild(new Machine(station, columnLayouts.get(station.lineKey) ?? null)),
      update: (drawn: Machine, station: StationLayout): void => drawn.update(station, columnLayouts.get(station.lineKey) ?? null),
    });
    this.arms = reuseByKey({
      existingDrawings: this.arms,
      layouts: floorLayout.stations,
      keyOf: stationKey,
      create: (station: StationLayout): Arm => this.armLayer.addChild(new Arm(station)),
      update: (drawn: Arm, station: StationLayout): void => drawn.update(station),
    });
    this.stationBlocks = reuseByKey({
      existingDrawings: this.stationBlocks,
      layouts: floorLayout.stations,
      keyOf: stationKey,
      create: (station: StationLayout): StationBlock => this.simplifiedLayer.addChild(new StationBlock(station)),
      update: (drawn: StationBlock, station: StationLayout): void => drawn.update(station),
    });
    // A column has no loader arm: its belt comes down onto the station.
    for (const [key, arm] of this.arms) {
      arm.visible = !columnLayouts.has(key.split("|")[0]!);
    }
  }

  private showGroupNames(floorLayout: FloorLayout): void {
    this.groupNames = reuseByKey({
      existingDrawings: this.groupNames,
      layouts: floorLayout.groups,
      keyOf: (group: GroupLayout): string => group.name,
      create: (groupLayout: GroupLayout): LineName =>
        this.chestLayer.addChild(
          new LineName(
            { lineKey: groupLayout.name, text: groupLayout.name, at: groupLayout.nameAt },
            GROUP_NAME_SIZE,
            groupLayout.rect.w - ROOM_WIDTH_BESIDE_GROUP_NAME,
          ),
        ),
      update: (lineName: LineName, groupLayout: GroupLayout): void =>
        lineName.update({ lineKey: groupLayout.name, text: groupLayout.name, at: groupLayout.nameAt }, groupLayout.rect.w - ROOM_WIDTH_BESIDE_GROUP_NAME),
    });
  }

  /** A factory's name is written above its top wall, at its left, clear of the tracks that leave a yard by that wall. */
  private showFactoryNames(floorLayout: FloorLayout): void {
    const factoryGateSpots: GateSpot[] = gateSpots(floorLayout);
    const factoryName = ({ factoryKey, name, rect }: FactoryLayout): LineNameLayout => ({ lineKey: factoryKey, text: name, at: { x: rect.x, y: rect.y - FACTORY_NAME_HEIGHT_ABOVE_WALL } });
    this.factoryNames = reuseByKey({
      existingDrawings: this.factoryNames,
      layouts: floorLayout.factories,
      keyOf: ({ factoryKey }: FactoryLayout): string => factoryKey,
      create: (factory: FactoryLayout): LineName => this.chestLayer.addChild(new LineName(factoryName(factory), GROUP_NAME_SIZE, wallWidthBeforeNorthGates(factory, factoryGateSpots))),
      update: (drawn: LineName, factory: FactoryLayout): void => drawn.update(factoryName(factory), wallWidthBeforeNorthGates(factory, factoryGateSpots)),
    });
  }

  /** Each line's name, small on the detailed floor and large on the simplified one. */
  private showLineNames(floorLayout: FloorLayout, columnLayouts: Map<string, ColumnLayout>): void {
    const lineNameMaxWidth = (lineKey: string): number => {
      const columnLayout: ColumnLayout | null = columnLayouts.get(lineKey) ?? null;
      if (columnLayout) {
        return columnLayout.right - columnLayout.left - 2 * COLUMN_NAME_AFTER_LEFT_EDGE;
      }
      const rowLayout: RowLayout | undefined = floorLayout.rows.find((candidate: RowLayout): boolean => candidate.lineKey === lineKey);
      return rowLayout ? rowLayout.endX - rowLayout.startX - ROOM_WIDTH_BESIDE_ROW_NAME : NAME_MAX_WIDTH_WITHOUT_ROW;
    };
    this.smallLineNames = reuseByKey({
      existingDrawings: this.smallLineNames,
      layouts: floorLayout.lineNames,
      keyOf: (name: LineNameLayout): string => name.lineKey,
      create: (name: LineNameLayout): LineName => this.nameLayer.addChild(new LineName(name, SMALL_NAME_SIZE, lineNameMaxWidth(name.lineKey))),
      update: (drawn: LineName, name: LineNameLayout): void => drawn.update(name, lineNameMaxWidth(name.lineKey)),
    });
    this.largeLineNames = reuseByKey({
      existingDrawings: this.largeLineNames,
      layouts: floorLayout.lineNames,
      keyOf: (name: LineNameLayout): string => name.lineKey,
      create: (name: LineNameLayout): LineName => this.simplifiedLayer.addChild(new LineName(name, LARGE_NAME_SIZE, lineNameMaxWidth(name.lineKey))),
      update: (drawn: LineName, name: LineNameLayout): void => drawn.update(name, lineNameMaxWidth(name.lineKey)),
    });
  }

  private listMovingParts(): void {
    this.beltList = [...this.belts.values()];
    this.beltCornerList = [...this.beltCorners.values()];
    this.mergerList = [...this.mergers.values()];
    this.machineList = [...this.machines.values()];
    this.armList = [...this.arms.values()];
    this.storageTankList = [...this.storageTanks.values()];
  }

  private forgetRemovedHoverable(): void {
    const drawn: unknown[] = [...this.machineList, ...this.storageTankList, ...this.silos.values(), ...this.spills.values(), ...this.parkedTanks.values(), ...this.orePatches.values()];
    if (this.currentHoverable && !drawn.includes(this.currentHoverable)) {
      this.currentHoverable = null;
    }
  }

  private showWorkItems(floorLayout: FloorLayout, reloadPlan: ReloadPlan): void {
    const travels: Map<number, Travel> = new Map((this.motion ? reloadPlan.travels : []).map((travel: Travel): [number, Travel] => [travel.workItemId, travel]));
    const nextDrawnWorkItems: Map<number, WorkItem> = this.showWorkItemsOnFloor(floorLayout, travels);
    this.removeGoneWorkItems(travels);
    this.drawnWorkItems = nextDrawnWorkItems;
  }

  /** Each item of the layout, taken from those drawn before; what stays in `drawnWorkItems` has left the floor. */
  private showWorkItemsOnFloor(floorLayout: FloorLayout, travels: Map<number, Travel>): Map<number, WorkItem> {
    const nextDrawnWorkItems: Map<number, WorkItem> = new Map();
    for (const workItemLayout of floorLayout.workItems) {
      const id: number = workItemLayout.workItem.work_item_id;
      const drawnWorkItem: WorkItem = this.drawnWorkItems.get(id) ?? this.takeWorkItem(workItemLayout);
      this.drawnWorkItems.delete(id);
      drawnWorkItem.update(workItemLayout);
      nextDrawnWorkItems.set(id, drawnWorkItem);
      const travel: Travel | undefined = travels.get(id);
      if (travel) {
        this.workItemTravel.send(drawnWorkItem, travel);
      } else {
        this.workItemLayer.addChild(drawnWorkItem);
        drawnWorkItem.place();
      }
    }
    return nextDrawnWorkItems;
  }

  private removeGoneWorkItems(travels: Map<number, Travel>): void {
    for (const [id, drawnWorkItem] of this.drawnWorkItems) {
      const travel: Travel | undefined = travels.get(id);
      if (travel?.leaves) {
        this.workItemTravel.send(drawnWorkItem, travel);
      } else {
        this.putAway(drawnWorkItem);
      }
    }
  }

  private takeWorkItem(workItemLayout: WorkItemLayout): WorkItem {
    const spareWorkItem: WorkItem | undefined = this.spareWorkItems.pop();
    if (spareWorkItem) {
      spareWorkItem.update(workItemLayout);
      return spareWorkItem;
    }
    return new WorkItem(workItemLayout, this.workItemTextures);
  }

  /** An item no longer on the floor is hidden and kept for reuse. */
  private putAway(drawnWorkItem: WorkItem): void {
    drawnWorkItem.visible = false;
    drawnWorkItem.setHighlighted(false);
    this.workItemLayer.addChild(drawnWorkItem);
    this.spareWorkItems.push(drawnWorkItem);
  }

  setSelection(floorSelection: FloorSelection | null): void {
    this.floorSelection = floorSelection;
    this.applySelection();
  }

  /**
   * `dimmed` says which items do not match the filters. `matched` counts the items of a place that match them and `loaded` those of
   * the rocket a silo is loading; both give null when the place shows its own total.
   */
  setDimming(dimmed: (workItem: FilteredWorkItem) => boolean, matchedWorkItemCountOf: (workItems: FilteredWorkItem[]) => number | null, matchedLoadingWorkItemCountOf: (silo: Silo) => number | null): void {
    this.dimmed = dimmed;
    this.matchedWorkItemCountOf = matchedWorkItemCountOf;
    this.matchedLoadingWorkItemCountOf = matchedLoadingWorkItemCountOf;
    this.applyDimming();
  }

  /** Shows on the silo what one feature released instead of its rocket, when the floor has a single silo; null shows the rocket. */
  setReleasedWorkItemCount(releasedWorkItemCount: number | null): void {
    this.releasedWorkItemCount = releasedWorkItemCount;
    this.applyReleasedCount();
  }

  private applySelection(): void {
    const floorSelection: FloorSelection | null = this.floorSelection;
    const selected = (stationLayout: { lineKey: string; step: { label: string } }): boolean =>
      floorSelection?.kind === FloorHitKind.Station && stationLayout.lineKey === floorSelection.lineKey && stationLayout.step.label === floorSelection.stepLabel;
    for (const machine of this.machines.values()) {
      machine.setSelected(selected(machine.layout));
    }
    for (const stationBlock of this.stationBlocks.values()) {
      stationBlock.setSelected(selected(stationBlock.stationLayout));
    }
    for (const storageTank of this.storageTanks.values()) {
      storageTank.setSelected(floorSelection?.kind === FloorHitKind.Storage && floorSelection.lineKey === storageTank.layout.lineKey);
    }
    for (const silo of this.silos.values()) {
      silo.setSelected(floorSelection?.kind === FloorHitKind.Silo && floorSelection.lineKey === silo.layout.lineKey);
    }
    for (const spill of this.spills.values()) {
      spill.setSelected(floorSelection?.kind === FloorHitKind.Spill && floorSelection.lineKey === spill.layout.lineKey);
    }
    for (const parkedTank of this.parkedTanks.values()) {
      parkedTank.setSelected(floorSelection?.kind === FloorHitKind.Parked && floorSelection.lineKey === parkedTank.layout.lineKey && floorSelection.label === parkedTank.layout.label);
    }
    for (const orePatch of this.orePatches.values()) {
      orePatch.setSelected(floorSelection?.kind === FloorHitKind.Ore && floorSelection.name === orePatch.layout.patch.name);
    }
    for (const drawnWorkItem of this.drawnWorkItems.values()) {
      drawnWorkItem.setHighlighted(floorSelection?.kind === FloorHitKind.Station && floorSelection.workItemId === drawnWorkItem.workItemLayout.workItem.work_item_id);
    }
  }

  private applyDimming(): void {
    for (const drawnWorkItem of this.drawnWorkItems.values()) {
      drawnWorkItem.setDimmed(this.dimmed(drawnWorkItem.workItemLayout.workItem));
    }
    for (const storageTank of this.storageTanks.values()) {
      storageTank.setMatchedWorkItemCount(this.matchedWorkItemCountOf(storageTank.layout.storageFloor.stored_work_items));
    }
    for (const stationBlock of this.stationBlocks.values()) {
      stationBlock.setMatchedWorkItemCount(this.matchedWorkItemCountOf(stationBlock.stationLayout.stationFloor.floor_work_items));
    }
    for (const spill of this.spills.values()) {
      spill.setMatchedWorkItemCount(this.matchedWorkItemCountOf(spill.layout.workItems));
    }
    for (const parkedTank of this.parkedTanks.values()) {
      parkedTank.setMatchedWorkItemCount(this.matchedWorkItemCountOf(parkedTank.layout.workItems));
    }
    for (const orePatch of this.orePatches.values()) {
      orePatch.setMatchedWorkItemCount(this.matchedWorkItemCountOf(orePatch.layout.patch.ore_work_items));
    }
    for (const silo of this.silos.values()) {
      silo.setMatchedWorkItemCount(this.matchedLoadingWorkItemCountOf(silo.layout.silo));
    }
  }

  private applyReleasedCount(): void {
    for (const silo of this.silos.values()) {
      silo.setFeatureWorkItemCount(this.silos.size === 1 ? this.releasedWorkItemCount : null);
    }
  }

  /**
   * Shows an area whole, as large as the view allows. The view opens on the first factory when the floor has several; on a phone, on
   * the height of that factory around its most troubled station. Gliding there is for the user's own moves, never with reduced motion.
   */
  private showWholeArea(shownArea: ShownArea, { glide = false }: { glide?: boolean } = {}): void {
    const floorLayout: FloorLayout | null = this.floorLayout;
    if (!floorLayout) {
      return;
    }
    this.lastShownArea = shownArea;
    // The top track of the whole floor would lie under the buttons over the view. A floor without tracks keeps the whole height.
    const coveredHeight: number = shownArea.kind === ShownAreaKind.WholeFloor && floorLayout.tracks.length > 0 ? this.coveredTopHeight() : 0;
    const room = (boxRect: Rect): number =>
      Math.min((this.viewSize.width - 2 * SHOWN_AREA_PADDING) / (boxRect.w * TILE), (this.viewSize.height - coveredHeight - 2 * SHOWN_AREA_PADDING) / (boxRect.h * TILE));
    const wholeRect: Rect = wholeFrame(floorLayout);
    this.camera.setMinScale(Math.min(room(wholeRect) * WHOLE_FLOOR_MIN_SHARE_OF_VIEW, 1));
    const framedRect: Rect = this.framedRectOf(shownArea, floorLayout);
    const scale: number = settledPixelsPerTile(room(framedRect) * TILE) / TILE;
    this.fitCamera(framedRect, { scale, coveredHeight, glide });
  }

  /** The part of the floor that shows an area, in tiles. */
  private framedRectOf(shownArea: ShownArea, floorLayout: FloorLayout): Rect {
    switch (shownArea.kind) {
      case ShownAreaKind.Opening:
        return this.openingRect(floorLayout);
      case ShownAreaKind.WholeFloor:
        return wholeFrame(floorLayout);
      case ShownAreaKind.Factory:
        return factoryFrame(floorLayout, shownArea.factoryKey) ?? wholeFrame(floorLayout);
    }
  }

  private openingRect(floorLayout: FloorLayout): Rect {
    const framedRect: Rect = initialFrame(floorLayout, this.viewSize);
    // A floor opened whole is framed with the ground around it, where the turrets fight.
    if (framedRect.w === floorLayout.width && framedRect.h === floorLayout.height) {
      return { x: -DEFENCE_APRON_WIDTH, y: -DEFENCE_APRON_WIDTH, w: framedRect.w + 2 * DEFENCE_APRON_WIDTH, h: framedRect.h + 2 * DEFENCE_APRON_WIDTH };
    }
    return framedRect;
  }

  /** Puts the camera on a part of the floor, below what the buttons cover. */
  private fitCamera(framedRect: Rect, { scale, coveredHeight, glide }: { scale: number; coveredHeight: number; glide: boolean }): void {
    const worldHeightUnderButtons: number = coveredHeight / scale;
    const worldBox: Box = {
      x: framedRect.x * TILE,
      y: framedRect.y * TILE - worldHeightUnderButtons,
      width: framedRect.w * TILE,
      height: framedRect.h * TILE + worldHeightUnderButtons,
    };
    this.camera.fit({ box: worldBox, viewSize: this.viewSize, scale, glide: glide && this.motion });
  }

  glideViewToWholeFloor(): void {
    this.showWholeArea({ kind: ShownAreaKind.WholeFloor }, { glide: true });
  }

  glideViewToWholeFactory(factoryKey: string): void {
    this.showWholeArea({ kind: ShownAreaKind.Factory, factoryKey }, { glide: true });
  }

  /** The silo or platform drawn for a line. */
  private siloOf(lineKey: string): RocketSilo | TrainPlatform | undefined {
    return this.silos.get(`${lineKey}|${Shipping.Rocket}`) ?? this.silos.get(`${lineKey}|${Shipping.Train}`);
  }

  /** What is drawn for a selection; undefined when it is no longer on the floor. */
  private hoverableFor(floorSelection: FloorSelection): Hoverable | undefined {
    switch (floorSelection.kind) {
      case FloorHitKind.Station:
        return this.machines.get(`${floorSelection.lineKey}|${floorSelection.stepLabel}`);
      case FloorHitKind.Storage:
        return this.storageTanks.get(floorSelection.lineKey);
      case FloorHitKind.Silo:
        return this.siloOf(floorSelection.lineKey);
      case FloorHitKind.Spill:
        return this.spills.get(floorSelection.lineKey);
      case FloorHitKind.Parked:
        return this.parkedTanks.get(`${floorSelection.lineKey}|${floorSelection.label}`);
      case FloorHitKind.Ore:
        return this.orePatches.get(floorSelection.name);
    }
  }

  /** Pans so what is selected is in view, when it is not. */
  reveal(floorSelection: FloorSelection): void {
    const selectedHoverable: Hoverable | undefined = this.hoverableFor(floorSelection);
    if (selectedHoverable) {
      const { rect }: StorageLayout | StationLayout | SiloLayout | SpillLayout | ParkedTankLayout | OreLayout = selectedHoverable.layout;
      this.camera.reveal(
        {
          x: rect.x * TILE,
          y: (rect.y - REVEALED_HEIGHT_ABOVE) * TILE,
          width: rect.w * TILE,
          height: (rect.h + (REVEALED_HEIGHT_ABOVE + REVEALED_HEIGHT_BELOW)) * TILE,
        },
        this.viewSize,
      );
    }
  }

  /** Where the station's body is on screen, in CSS pixels from the canvas' top-left; for scripted checks. */
  stationScreenCentre(lineKey: string, stepLabel: string): Point | null {
    const machine: Machine | undefined = this.machines.get(`${lineKey}|${stepLabel}`);
    if (!machine) {
      return null;
    }
    const { rect }: StationLayout = machine.layout;
    return this.camera.worldToScreen({ x: (rect.x + rect.w / 2) * TILE, y: (rect.y + STATION_CHECK_POINT_OFFSET_Y) * TILE });
  }

  /** Where the line's storage tank is on screen, in CSS pixels from the canvas' top-left; for scripted checks. */
  storageScreenCentre(lineKey: string): Point | null {
    const storageTank: StorageTank | undefined = this.storageTanks.get(lineKey);
    if (!storageTank) {
      return null;
    }
    const { rect }: StorageLayout = storageTank.layout;
    return this.camera.worldToScreen({ x: (rect.x + rect.w / 2) * TILE, y: (rect.y + rect.h / 2) * TILE });
  }

  /** Centres the view on a point of the floor (in tiles) at `pixelsPerTile`; for scripted checks. */
  lookAt(x: number, y: number, pixelsPerTile: number): void {
    this.workItemTooltip.hide();
    this.camera.lookAt({ x: x * TILE, y: y * TILE }, pixelsPerTile / TILE, this.viewSize);
  }

  /** For scripted checks: the zoom level, whether items travel, and the ticker's smoothed work per frame. */
  stats(): { detail: number; travelling: boolean; workMs: number; frames: number; workItems: number } {
    return {
      detail: detailLevel(this.camera.scale * TILE),
      travelling: this.workItemTravel.travelling,
      workMs: this.workMs,
      frames: this.frameCount,
      workItems: this.drawnWorkItems.size,
    };
  }

  destroy(): void {
    this.resizeObserver.disconnect();
    this.reducedMotion.removeEventListener("change", this.onMotionChange);
    this.camera.destroy();
    this.app.destroy(true, { children: true });
    this.beltTextures.moving.destroy(true);
    this.beltTextures.stopped.destroy(true);
    destroyWorkItemTextures(this.workItemTextures);
  }
}
