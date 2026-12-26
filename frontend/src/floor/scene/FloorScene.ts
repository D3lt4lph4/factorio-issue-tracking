// The drawn floor: a Pixi application that assembles tiles, the turrets and biters around them, belts, junctions, mergers, exit chests, rocket silos, storage tanks, spilled items, ore patches, machines, arms and items from a floor layout,
// animates them on one ticker, runs the items' travels, switches between the detailed and simplified floor with the zoom, and reports taps and hovers.
// It draws; it must not fetch data or hold the selection or filters (it is told them), nor decide which items travel (it is given a plan).
import type { Silo } from "../../api/generated/Silo";
import { Application, Container } from "pixi.js";
import type { FilteredWorkItem } from "../dimming";
import { detailLevel, settledPixelsPerTile } from "../layout/detailLevel";
import type { FactoryLayout } from "../layout/factory/factoryLayout";
import type { FloorLayout } from "../layout/floorLayout";
import { COLUMN_NAME_AFTER_LEFT_EDGE } from "../layout/floorMeasures";
import type { ColumnLayout, WorkItemLayout, SiloLayout } from "../layout/line/lineLayout";
import { type FloorHit, hitTest } from "../layout/hitTest";
import { factoryFrame, initialFrame, wholeFrame } from "../layout/initialFrame";
import type { Rect, Size } from "../layout/geometry";
import type { ReloadPlan, Travel } from "../travel/travelPlan";
import { Arm } from "./Arm";
import { Belt, type BeltTextures, createBeltTextures } from "./Belt";
import { BeltCorner } from "./BeltCorner";
import { BeltTee } from "./BeltTee";
import { Camera } from "./Camera";
import { Chest } from "./Chest";
import { Defence, DEFENCE_APRON_WIDTH } from "./Defence";
import { DetailLevel } from "./DetailLevel";
import { FloorTiles } from "./FloorTiles";
import { floorColour, TILE } from "./floorPalette";
import { gateSpots, wallWidthBeforeNorthGates } from "./gates";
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

/** What is selected on the floor: a station (and maybe one of its items), a storage, a silo, spilled items or an ore patch; the same shape as a tap's hit. */
export type FloorSelection = FloorHit;

/** What shows an outline under the pointer. */
type Hoverable = Machine | StorageTank | RocketSilo | TrainPlatform | Spill | ParkedTank | OrePatch;

/** Screen pixels around a tap that still reach a target, so small items stay tappable by a finger. */
const TOUCH_REACH = 14;
const MOUSE_REACH = 4;
const SMALL_NAME_SIZE = 15;
const LARGE_NAME_SIZE = 30;
const GROUP_NAME_SIZE = 22;

/** The farthest a tap reaches around itself, however far out the zoom is. In tiles. */
const MAX_TAP_REACH = 0.6;
/** From this level of detail on, the work items answer to taps and to the pointer. */
const WORK_ITEMS_ANSWER_FROM_DETAIL_LEVEL = 0.5;

/** Room for the names, in tiles. */
const ROOM_WIDTH_BESIDE_GROUP_NAME = 0.8;
const FACTORY_NAME_HEIGHT_ABOVE_WALL = 1;
const ROOM_WIDTH_BESIDE_ROW_NAME = 0.6;
const NAME_MAX_WIDTH_WITHOUT_ROW = 8;

const MIN_CANVAS_SIZE = 1;
/** The user can zoom out until the whole floor takes this share of the view. */
const WHOLE_FLOOR_MIN_SHARE_OF_VIEW = 0.35;
/** What is shown above and below a revealed place along with it, in tiles. */
const REVEALED_HEIGHT_ABOVE = 1;
const REVEALED_HEIGHT_BELOW = 0.5;
/** From the top of a station to the point of it that scripted checks aim at, in tiles. */
const STATION_CHECK_POINT_OFFSET_Y = 0.4;

/** The smoothed work per frame is mostly what it was, plus a little of the last frame's. */
const PREVIOUS_WORK_SHARE = 0.95;
const LAST_FRAME_WORK_SHARE = 0.05;

const stationKey = (layout: { lineKey: string; step: { label: string } }) => `${layout.lineKey}|${layout.step.label}`;

/** The host the floor is drawn in, and what it tells the page and asks of it. */
interface FloorSceneSetup {
  host: HTMLElement;
  onSelect: (hit: FloorHit | null) => void;
  /** How much of the top of the view the page covers with the buttons that move it, in CSS pixels; they may wrap onto more rows when the view narrows. */
  coveredTopHeight: () => number;
}

/** What the view can be asked to show whole: what it opens on, the floor with its tracks, or one factory. */
type ShownArea = { kind: "opening" } | { kind: "wholeFloor" } | { kind: "factory"; factoryKey: string };

/** Only a column ships by train. */
function columnOfPlatform({ lineKey }: SiloLayout, columnLayouts: Map<string, ColumnLayout>): ColumnLayout {
  const columnLayout = columnLayouts.get(lineKey);
  if (!columnLayout) {
    throw new Error(`Drawing the train platform of the line ${lineKey}: the layout holds no column of this line.`);
  }
  return columnLayout;
}

export class FloorScene {
  private readonly world = new Container();
  private readonly tilesLayer = new Container();
  private readonly defenceLayer = new Container();
  private readonly railLayer = new Container();
  private readonly beltLayer = new Container();
  private readonly chestLayer = new Container();
  private readonly machineLayer = new Container();
  private readonly workItemLayer = new Container();
  private readonly armLayer = new Container();
  private readonly nameLayer = new Container();
  private readonly travelLayer = new Container();
  private readonly simplifiedLayer = new Container();
  private readonly camera: Camera;
  private readonly beltTextures: BeltTextures;
  private readonly workItemTextures: WorkItemTextures;
  private readonly workItemTravel: WorkItemTravel;
  private readonly detailLevel: DetailLevel;
  private readonly workItemTooltip = new WorkItemTooltip();
  private readonly resizeObserver: ResizeObserver;
  private readonly reducedMotion = window.matchMedia("(prefers-reduced-motion: reduce)");
  private readonly onMotionChange = () => this.settle();
  private floorLayout: FloorLayout | null = null;
  private floorTiles: FloorTiles | null = null;
  private defence: Defence | null = null;
  private belts = new Map<string, Belt>();
  private beltCorners = new Map<string, BeltCorner>();
  private beltTees = new Map<string, BeltTee>();
  private mergers = new Map<string, Merger>();
  private chests = new Map<string, Chest>();
  private silos = new Map<string, RocketSilo | TrainPlatform>();
  private railway: Railway | null = null;
  private groupNames = new Map<string, LineName>();
  private factoryNames = new Map<string, LineName>();
  private spills = new Map<string, Spill>();
  private parkedTanks = new Map<string, ParkedTank>();
  private orePatches = new Map<string, OrePatch>();
  private storageTanks = new Map<string, StorageTank>();
  private machines = new Map<string, Machine>();
  private arms = new Map<string, Arm>();
  private stationBlocks = new Map<string, StationBlock>();
  private smallLineNames = new Map<string, LineName>();
  private largeLineNames = new Map<string, LineName>();
  private drawnWorkItems = new Map<number, WorkItem>();
  private readonly spareWorkItems: WorkItem[] = [];
  /** Flat lists of what moves, rebuilt on each reload so the ticker walks arrays without allocating. */
  private beltList: Belt[] = [];
  private beltCornerList: BeltCorner[] = [];
  private mergerList: Merger[] = [];
  private machineList: Machine[] = [];
  private armList: Arm[] = [];
  private storageTankList: StorageTank[] = [];
  private viewSize: Size;
  private lastShownArea: ShownArea = { kind: "opening" };
  private floorSelection: FloorSelection | null = null;
  private dimmed: (workItem: FilteredWorkItem) => boolean = () => false;
  private matched: (workItems: FilteredWorkItem[]) => number | null = () => null;
  private loaded: (silo: Silo) => number | null = () => null;
  private releasedCount: number | null = null;
  private currentHoverable: Hoverable | null = null;
  private seconds = 0;
  /** Milliseconds spent in the ticker's work per frame, smoothed; for the stress measurement. */
  private workMs = 0;
  private frameCount = 0;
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
      (drawnWorkItem) => {
        this.workItemLayer.addChild(drawnWorkItem);
        drawnWorkItem.place();
      },
      (drawnWorkItem) => this.putAway(drawnWorkItem),
    );
    this.camera = new Camera({
      world: this.world,
      element: app.canvas,
      onTap: (screen, pointerType) => this.tap(screen, pointerType),
      onHover: (screen) => this.hover(screen),
      onInteract: () => {
        this.workItemTravel.finishAll();
        this.workItemTooltip.hide();
      },
    });
    app.ticker.add((ticker) => this.animate(ticker.deltaMS));
    this.reducedMotion.addEventListener("change", this.onMotionChange);
    this.resizeObserver = new ResizeObserver(() => this.resize());
    this.resizeObserver.observe(host);
  }

  static async create(floorSceneSetup: FloorSceneSetup): Promise<FloorScene> {
    const { host } = floorSceneSetup;
    const app = new Application();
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
    const startedMs = performance.now();
    this.camera.advance(deltaMs);
    this.detailLevel.apply(this.camera.scale * TILE);
    for (let index = 0; index < this.storageTankList.length; index += 1) {
      this.storageTankList[index]!.setDetail(this.detailLevel.current);
    }
    if (this.workItemTooltip.visible && this.detailLevel.current < WORK_ITEMS_ANSWER_FROM_DETAIL_LEVEL) {
      this.workItemTooltip.hide();
    }
    if (this.motion) {
      this.seconds += deltaMs / MILLISECONDS_PER_SECOND;
      const seconds = this.seconds;
      for (let index = 0; index < this.beltList.length; index += 1) {
        this.beltList[index]!.advance(deltaMs);
      }
      for (let index = 0; index < this.beltCornerList.length; index += 1) {
        this.beltCornerList[index]!.advance(deltaMs);
      }
      for (let index = 0; index < this.mergerList.length; index += 1) {
        this.mergerList[index]!.advance(deltaMs);
      }
      for (let index = 0; index < this.machineList.length; index += 1) {
        this.machineList[index]!.animate(deltaMs, seconds);
      }
      for (let index = 0; index < this.armList.length; index += 1) {
        this.armList[index]!.animate(seconds);
      }
      for (let index = 0; index < this.storageTankList.length; index += 1) {
        this.storageTankList[index]!.animate(deltaMs);
      }
      if (this.railway) {
        this.railway.animate(seconds);
        this.defence?.setGates(this.railway.gateOpenings());
      }
      this.workItemTravel.advance(deltaMs);
      this.defence?.advance(deltaMs);
    }
    this.workMs = this.workMs * PREVIOUS_WORK_SHARE + (performance.now() - startedMs) * LAST_FRAME_WORK_SHARE;
    this.frameCount += 1;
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
    const width = this.host.clientWidth;
    const height = this.host.clientHeight;
    if (width === 0 || height === 0 || (width === this.viewSize.width && height === this.viewSize.height)) {
      return;
    }
    this.app.renderer.resize(width, height);
    const previousViewSize = this.viewSize;
    this.viewSize = { width, height };
    if (this.camera.fitted) {
      this.showWholeArea(this.lastShownArea);
    } else {
      this.camera.resized(previousViewSize, this.viewSize);
    }
  }

  private worldPoint(screen: { x: number; y: number }): { x: number; y: number } {
    const world = this.camera.screenToWorld(screen);
    return { x: world.x / TILE, y: world.y / TILE };
  }

  private tap(screen: { x: number; y: number }, pointerType: string): void {
    if (!this.floorLayout) {
      return;
    }
    const reach = (pointerType === "mouse" ? MOUSE_REACH : TOUCH_REACH) / this.camera.scale / TILE;
    this.onSelect(
      hitTest(this.floorLayout, this.worldPoint(screen), {
        tolerance: Math.min(reach, MAX_TAP_REACH),
        withWorkItems: this.detailLevel.current >= WORK_ITEMS_ANSWER_FROM_DETAIL_LEVEL,
      }),
    );
  }

  private hover(screen: { x: number; y: number } | null): void {
    const detailed = this.detailLevel.current >= WORK_ITEMS_ANSWER_FROM_DETAIL_LEVEL;
    const floorHit =
      screen && this.floorLayout
        ? hitTest(this.floorLayout, this.worldPoint(screen), { tolerance: MOUSE_REACH / this.camera.scale / TILE, withWorkItems: detailed })
        : null;
    let nextHoverable: Hoverable | null = null;
    if (floorHit?.kind === "station") {
      nextHoverable = this.machines.get(`${floorHit.lineKey}|${floorHit.stepLabel}`) ?? null;
    } else if (floorHit?.kind === "storage") {
      nextHoverable = this.storageTanks.get(floorHit.lineKey) ?? null;
    } else if (floorHit?.kind === "silo") {
      nextHoverable = this.siloOf(floorHit.lineKey) ?? null;
    } else if (floorHit?.kind === "spill") {
      nextHoverable = this.spills.get(floorHit.lineKey) ?? null;
    } else if (floorHit?.kind === "parked") {
      nextHoverable = this.parkedTanks.get(`${floorHit.lineKey}|${floorHit.label}`) ?? null;
    } else if (floorHit?.kind === "ore") {
      nextHoverable = this.orePatches.get(floorHit.name) ?? null;
    }
    if (nextHoverable !== this.currentHoverable) {
      this.currentHoverable?.setHovered(false);
      nextHoverable?.setHovered(true);
      this.currentHoverable = nextHoverable;
    }
    const drawnWorkItem = floorHit?.kind === "station" && floorHit.workItemId !== null ? this.drawnWorkItems.get(floorHit.workItemId) : undefined;
    if (screen && drawnWorkItem) {
      this.workItemTooltip.show(drawnWorkItem.workItemLayout.workItem, screen, this.viewSize);
    } else {
      this.workItemTooltip.hide();
    }
    this.app.canvas.style.cursor = floorHit ? "pointer" : "";
  }

  /**
   * Replaces what is drawn, reusing what can be reused; frames the view the first time.
   * `reloadPlan` says which items travel (the first-load slide, or the trips after a reload).
   */
  show(floorLayout: FloorLayout, reloadPlan: ReloadPlan): void {
    const first = this.floorLayout === null;
    this.floorLayout = floorLayout;
    this.workItemTravel.finishAll();

    if (this.floorTiles) {
      this.floorTiles.update(floorLayout);
    } else {
      this.floorTiles = new FloorTiles(this.app.renderer, floorLayout);
      this.tilesLayer.addChild(this.floorTiles);
    }
    if (this.defence) {
      this.defence.update(floorLayout);
    } else {
      this.defence = this.defenceLayer.addChild(new Defence(floorLayout));
    }

    this.belts = reuseByKey({
      existing: this.belts,
      layouts: floorLayout.belts,
      keyOf: (belt) => `${belt.lineKey}|${belt.stepLabel ?? belt.flow}`,
      create: (belt) => this.beltLayer.addChild(new Belt(belt, this.beltTextures)),
      update: (drawn, belt) => drawn.update(belt),
    });
    const junctionKey = (junction: { lineKey: string; rect: Rect }) => `${junction.lineKey}|${junction.rect.y}`;
    this.beltCorners = reuseByKey({
      existing: this.beltCorners,
      layouts: floorLayout.junctions.filter((junction) => junction.kind === "corner"),
      keyOf: junctionKey,
      create: (junction) => this.beltLayer.addChild(new BeltCorner(junction)),
      update: (drawn, junction) => drawn.update(junction),
    });
    this.beltTees = reuseByKey({
      existing: this.beltTees,
      layouts: floorLayout.junctions.filter((junction) => junction.kind === "tee"),
      keyOf: junctionKey,
      create: (junction) => this.beltLayer.addChild(new BeltTee(junction)),
      update: (drawn, junction) => drawn.update(junction),
    });
    this.mergers = reuseByKey({
      existing: this.mergers,
      layouts: floorLayout.mergers,
      keyOf: (merger) => merger.intoLineKey,
      create: (merger) => this.beltLayer.addChild(new Merger(merger)),
      update: (drawn, merger) => drawn.update(merger),
    });
    this.chests = reuseByKey({
      existing: this.chests,
      layouts: floorLayout.chests,
      keyOf: (chest) => `${chest.lineKey}|${chest.exitLabel}`,
      create: (chest) => this.chestLayer.addChild(new Chest(chest)),
      update: (drawn, chest) => drawn.update(chest),
    });
    const columnLayouts = new Map(floorLayout.columns.map((column) => [column.lineKey, column]));
    const columnLayoutOf = (lineKey: string) => columnLayouts.get(lineKey) ?? null;
    this.silos = reuseByKey({
      existing: this.silos,
      layouts: floorLayout.silos,
      keyOf: (silo) => `${silo.lineKey}|${silo.vehicle}`,
      create: (silo) => this.chestLayer.addChild(silo.vehicle === "train" ? new TrainPlatform(silo, columnOfPlatform(silo, columnLayouts)) : new RocketSilo(silo, columnLayoutOf(silo.lineKey))),
      update: (drawn, silo) => {
        if (drawn instanceof TrainPlatform) {
          drawn.update(silo, columnOfPlatform(silo, columnLayouts));
        } else {
          drawn.update(silo, columnLayoutOf(silo.lineKey));
        }
      },
    });
    if (floorLayout.tracks.length === 0) {
      this.railway?.destroy({ children: true });
      this.railway = null;
    } else if (this.railway) {
      this.railway.update(floorLayout);
    } else {
      this.railway = this.railLayer.addChild(new Railway(floorLayout));
    }
    this.spills = reuseByKey({
      existing: this.spills,
      layouts: floorLayout.spills,
      keyOf: (spill) => spill.lineKey,
      create: (spill) => this.chestLayer.addChild(new Spill(spill)),
      update: (drawn, spill) => drawn.update(spill),
    });
    this.parkedTanks = reuseByKey({
      existing: this.parkedTanks,
      layouts: floorLayout.parkedTanks,
      keyOf: (tank) => `${tank.lineKey}|${tank.label}`,
      create: (tank) => this.chestLayer.addChild(new ParkedTank(tank)),
      update: (drawn, tank) => drawn.update(tank),
    });
    this.orePatches = reuseByKey({
      existing: this.orePatches,
      layouts: floorLayout.ores,
      keyOf: (ore) => ore.patch.name,
      create: (ore) => this.chestLayer.addChild(new OrePatch(ore)),
      update: (drawn, ore) => drawn.update(ore),
    });
    this.storageTanks = reuseByKey({
      existing: this.storageTanks,
      layouts: floorLayout.storages,
      keyOf: (storage) => storage.lineKey,
      create: (storage) => this.chestLayer.addChild(new StorageTank(storage, columnLayoutOf(storage.lineKey))),
      update: (drawn, storage) => drawn.update(storage, columnLayoutOf(storage.lineKey)),
    });
    this.machines = reuseByKey({
      existing: this.machines,
      layouts: floorLayout.stations,
      keyOf: stationKey,
      create: (station) => this.machineLayer.addChild(new Machine(station, columnLayoutOf(station.lineKey))),
      update: (drawn, station) => drawn.update(station, columnLayoutOf(station.lineKey)),
    });
    this.arms = reuseByKey({
      existing: this.arms,
      layouts: floorLayout.stations,
      keyOf: stationKey,
      create: (station) => this.armLayer.addChild(new Arm(station)),
      update: (drawn, station) => drawn.update(station),
    });
    this.stationBlocks = reuseByKey({
      existing: this.stationBlocks,
      layouts: floorLayout.stations,
      keyOf: stationKey,
      create: (station) => this.simplifiedLayer.addChild(new StationBlock(station)),
      update: (drawn, station) => drawn.update(station),
    });
    // A column has no loader arm: its belt comes down onto the station.
    for (const [key, arm] of this.arms) {
      arm.visible = !columnLayouts.has(key.split("|")[0]!);
    }
    this.groupNames = reuseByKey({
      existing: this.groupNames,
      layouts: floorLayout.groups,
      keyOf: (group) => group.name,
      create: (groupLayout) =>
        this.chestLayer.addChild(
          new LineName(
            { lineKey: groupLayout.name, text: groupLayout.name, at: groupLayout.nameAt },
            GROUP_NAME_SIZE,
            groupLayout.rect.w - ROOM_WIDTH_BESIDE_GROUP_NAME,
          ),
        ),
      update: (lineName, groupLayout) =>
        lineName.update({ lineKey: groupLayout.name, text: groupLayout.name, at: groupLayout.nameAt }, groupLayout.rect.w - ROOM_WIDTH_BESIDE_GROUP_NAME),
    });
    // A factory's name is written above its top wall, at its left, clear of the tracks that leave a yard by that wall.
    const factoryGateSpots = gateSpots(floorLayout);
    const factoryName = ({ factoryKey, name, rect }: FactoryLayout) => ({ lineKey: factoryKey, text: name, at: { x: rect.x, y: rect.y - FACTORY_NAME_HEIGHT_ABOVE_WALL } });
    this.factoryNames = reuseByKey({
      existing: this.factoryNames,
      layouts: floorLayout.factories,
      keyOf: ({ factoryKey }) => factoryKey,
      create: (factory) => this.chestLayer.addChild(new LineName(factoryName(factory), GROUP_NAME_SIZE, wallWidthBeforeNorthGates(factory, factoryGateSpots))),
      update: (drawn, factory) => drawn.update(factoryName(factory), wallWidthBeforeNorthGates(factory, factoryGateSpots)),
    });
    const lineNameMaxWidth = (lineKey: string) => {
      const columnLayout = columnLayoutOf(lineKey);
      if (columnLayout) {
        return columnLayout.right - columnLayout.left - 2 * COLUMN_NAME_AFTER_LEFT_EDGE;
      }
      const rowLayout = floorLayout.rows.find((candidate) => candidate.lineKey === lineKey);
      return rowLayout ? rowLayout.endX - rowLayout.startX - ROOM_WIDTH_BESIDE_ROW_NAME : NAME_MAX_WIDTH_WITHOUT_ROW;
    };
    this.smallLineNames = reuseByKey({
      existing: this.smallLineNames,
      layouts: floorLayout.lineNames,
      keyOf: (name) => name.lineKey,
      create: (name) => this.nameLayer.addChild(new LineName(name, SMALL_NAME_SIZE, lineNameMaxWidth(name.lineKey))),
      update: (drawn, name) => drawn.update(name, lineNameMaxWidth(name.lineKey)),
    });
    this.largeLineNames = reuseByKey({
      existing: this.largeLineNames,
      layouts: floorLayout.lineNames,
      keyOf: (name) => name.lineKey,
      create: (name) => this.simplifiedLayer.addChild(new LineName(name, LARGE_NAME_SIZE, lineNameMaxWidth(name.lineKey))),
      update: (drawn, name) => drawn.update(name, lineNameMaxWidth(name.lineKey)),
    });
    this.beltList = [...this.belts.values()];
    this.beltCornerList = [...this.beltCorners.values()];
    this.mergerList = [...this.mergers.values()];
    this.machineList = [...this.machines.values()];
    this.armList = [...this.arms.values()];
    this.storageTankList = [...this.storageTanks.values()];
    const drawn: unknown[] = [...this.machineList, ...this.storageTankList, ...this.silos.values(), ...this.spills.values(), ...this.parkedTanks.values(), ...this.orePatches.values()];
    if (this.currentHoverable && !drawn.includes(this.currentHoverable)) {
      this.currentHoverable = null;
    }
    this.workItemTooltip.hide();

    this.showWorkItems(floorLayout, reloadPlan);
    this.applySelection();
    this.applyDimming();
    this.applyReleasedCount();
    if (!this.motion) {
      this.settle();
    }
    if (first) {
      this.showWholeArea({ kind: "opening" });
    }
  }

  private showWorkItems(floorLayout: FloorLayout, reloadPlan: ReloadPlan): void {
    const travels = new Map<number, Travel>((this.motion ? reloadPlan.travels : []).map((travel) => [travel.workItemId, travel]));
    const nextDrawnWorkItems = new Map<number, WorkItem>();
    for (const workItemLayout of floorLayout.workItems) {
      const id = workItemLayout.workItem.work_item_id;
      const drawnWorkItem = this.drawnWorkItems.get(id) ?? this.takeWorkItem(workItemLayout);
      this.drawnWorkItems.delete(id);
      drawnWorkItem.update(workItemLayout);
      nextDrawnWorkItems.set(id, drawnWorkItem);
      const travel = travels.get(id);
      if (travel) {
        this.workItemTravel.send(drawnWorkItem, travel);
      } else {
        this.workItemLayer.addChild(drawnWorkItem);
        drawnWorkItem.place();
      }
    }
    for (const [id, drawnWorkItem] of this.drawnWorkItems) {
      const travel = travels.get(id);
      if (travel?.leaves) {
        this.workItemTravel.send(drawnWorkItem, travel);
      } else {
        this.putAway(drawnWorkItem);
      }
    }
    this.drawnWorkItems = nextDrawnWorkItems;
  }

  private takeWorkItem(workItemLayout: WorkItemLayout): WorkItem {
    const spareWorkItem = this.spareWorkItems.pop();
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
  setDimming(dimmed: (workItem: FilteredWorkItem) => boolean, matched: (workItems: FilteredWorkItem[]) => number | null, loaded: (silo: Silo) => number | null): void {
    this.dimmed = dimmed;
    this.matched = matched;
    this.loaded = loaded;
    this.applyDimming();
  }

  /** Shows on the silo what one feature released instead of its rocket, when the floor has a single silo; null shows the rocket. */
  setReleasedCount(count: number | null): void {
    this.releasedCount = count;
    this.applyReleasedCount();
  }

  private applySelection(): void {
    const floorSelection = this.floorSelection;
    const selected = (layout: { lineKey: string; step: { label: string } }) =>
      floorSelection?.kind === "station" && layout.lineKey === floorSelection.lineKey && layout.step.label === floorSelection.stepLabel;
    for (const machine of this.machines.values()) {
      machine.setSelected(selected(machine.layout));
    }
    for (const stationBlock of this.stationBlocks.values()) {
      stationBlock.setSelected(selected(stationBlock.stationLayout));
    }
    for (const storageTank of this.storageTanks.values()) {
      storageTank.setSelected(floorSelection?.kind === "storage" && floorSelection.lineKey === storageTank.layout.lineKey);
    }
    for (const silo of this.silos.values()) {
      silo.setSelected(floorSelection?.kind === "silo" && floorSelection.lineKey === silo.layout.lineKey);
    }
    for (const spill of this.spills.values()) {
      spill.setSelected(floorSelection?.kind === "spill" && floorSelection.lineKey === spill.layout.lineKey);
    }
    for (const parkedTank of this.parkedTanks.values()) {
      parkedTank.setSelected(floorSelection?.kind === "parked" && floorSelection.lineKey === parkedTank.layout.lineKey && floorSelection.label === parkedTank.layout.label);
    }
    for (const orePatch of this.orePatches.values()) {
      orePatch.setSelected(floorSelection?.kind === "ore" && floorSelection.name === orePatch.layout.patch.name);
    }
    for (const drawnWorkItem of this.drawnWorkItems.values()) {
      drawnWorkItem.setHighlighted(floorSelection?.kind === "station" && floorSelection.workItemId === drawnWorkItem.workItemLayout.workItem.work_item_id);
    }
  }

  private applyDimming(): void {
    for (const drawnWorkItem of this.drawnWorkItems.values()) {
      drawnWorkItem.setDimmed(this.dimmed(drawnWorkItem.workItemLayout.workItem));
    }
    for (const storageTank of this.storageTanks.values()) {
      storageTank.setMatched(this.matched(storageTank.layout.storage.stored_work_items));
    }
    for (const stationBlock of this.stationBlocks.values()) {
      stationBlock.setMatched(this.matched(stationBlock.stationLayout.station.floor_work_items));
    }
    for (const spill of this.spills.values()) {
      spill.setMatched(this.matched(spill.layout.workItems));
    }
    for (const parkedTank of this.parkedTanks.values()) {
      parkedTank.setMatched(this.matched(parkedTank.layout.workItems));
    }
    for (const orePatch of this.orePatches.values()) {
      orePatch.setMatched(this.matched(orePatch.layout.patch.stray_work_items));
    }
    for (const silo of this.silos.values()) {
      silo.setMatched(this.loaded(silo.layout.silo));
    }
  }

  private applyReleasedCount(): void {
    for (const silo of this.silos.values()) {
      silo.setFeatureCount(this.silos.size === 1 ? this.releasedCount : null);
    }
  }

  /**
   * Shows an area whole, as large as the view allows. The view opens on the first factory when the floor has several; on a phone, on
   * the height of that factory around its most troubled station. Gliding there is for the user's own moves, never with reduced motion.
   */
  private showWholeArea(shownArea: ShownArea, { glide = false }: { glide?: boolean } = {}): void {
    const floorLayout = this.floorLayout;
    if (!floorLayout) {
      return;
    }
    this.lastShownArea = shownArea;
    const padding = 12;
    // The top track of the whole floor would lie under the buttons over the view. A floor without tracks keeps the whole height.
    const coveredHeight = shownArea.kind === "wholeFloor" && floorLayout.tracks.length > 0 ? this.coveredTopHeight() : 0;
    const room = (boxRect: Rect) =>
      Math.min((this.viewSize.width - 2 * padding) / (boxRect.w * TILE), (this.viewSize.height - coveredHeight - 2 * padding) / (boxRect.h * TILE));
    const wholeRect = wholeFrame(floorLayout);
    this.camera.setMinScale(Math.min(room(wholeRect) * WHOLE_FLOOR_MIN_SHARE_OF_VIEW, 1));
    let framedRect = wholeRect;
    if (shownArea.kind === "opening") {
      framedRect = initialFrame(floorLayout, this.viewSize);
      // A floor opened whole is framed with the ground around it, where the turrets fight.
      if (framedRect.w === floorLayout.width && framedRect.h === floorLayout.height) {
        framedRect = { x: -DEFENCE_APRON_WIDTH, y: -DEFENCE_APRON_WIDTH, w: framedRect.w + 2 * DEFENCE_APRON_WIDTH, h: framedRect.h + 2 * DEFENCE_APRON_WIDTH };
      }
    } else if (shownArea.kind === "factory") {
      framedRect = factoryFrame(floorLayout, shownArea.factoryKey) ?? wholeRect;
    }
    const scale = settledPixelsPerTile(room(framedRect) * TILE) / TILE;
    const worldHeightUnderButtons = coveredHeight / scale;
    const worldBox = {
      x: framedRect.x * TILE,
      y: framedRect.y * TILE - worldHeightUnderButtons,
      width: framedRect.w * TILE,
      height: framedRect.h * TILE + worldHeightUnderButtons,
    };
    this.camera.fit({ box: worldBox, viewSize: this.viewSize, scale, glide: glide && this.motion });
  }

  glideViewToWholeFloor(): void {
    this.showWholeArea({ kind: "wholeFloor" }, { glide: true });
  }

  glideViewToWholeFactory(factoryKey: string): void {
    this.showWholeArea({ kind: "factory", factoryKey }, { glide: true });
  }

  /** The silo or platform drawn for a line. */
  private siloOf(lineKey: string): RocketSilo | TrainPlatform | undefined {
    return this.silos.get(`${lineKey}|rocket`) ?? this.silos.get(`${lineKey}|train`);
  }

  /** What is drawn for a selection; undefined when it is no longer on the floor. */
  private drawnFor(floorSelection: FloorSelection): Hoverable | undefined {
    switch (floorSelection.kind) {
      case "station":
        return this.machines.get(`${floorSelection.lineKey}|${floorSelection.stepLabel}`);
      case "storage":
        return this.storageTanks.get(floorSelection.lineKey);
      case "silo":
        return this.siloOf(floorSelection.lineKey);
      case "spill":
        return this.spills.get(floorSelection.lineKey);
      case "parked":
        return this.parkedTanks.get(`${floorSelection.lineKey}|${floorSelection.label}`);
      case "ore":
        return this.orePatches.get(floorSelection.name);
    }
  }

  /** Pans so what is selected is in view, when it is not. */
  reveal(floorSelection: FloorSelection): void {
    const selectedHoverable = this.drawnFor(floorSelection);
    if (selectedHoverable) {
      const { rect } = selectedHoverable.layout;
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
  stationScreenCentre(lineKey: string, stepLabel: string): { x: number; y: number } | null {
    const machine = this.machines.get(`${lineKey}|${stepLabel}`);
    if (!machine) {
      return null;
    }
    const { rect } = machine.layout;
    return this.camera.worldToScreen({ x: (rect.x + rect.w / 2) * TILE, y: (rect.y + STATION_CHECK_POINT_OFFSET_Y) * TILE });
  }

  /** Where the line's storage tank is on screen, in CSS pixels from the canvas' top-left; for scripted checks. */
  storageScreenCentre(lineKey: string): { x: number; y: number } | null {
    const storageTank = this.storageTanks.get(lineKey);
    if (!storageTank) {
      return null;
    }
    const { rect } = storageTank.layout;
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
