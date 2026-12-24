// The drawn floor: a Pixi application that assembles tiles, the turrets and biters around them, belts, junctions, mergers, exit chests, rocket silos, storage tanks, spilled items, ore patches, machines, arms and items from a floor layout,
// animates them on one ticker, runs the items' travels, switches between the detailed and simplified floor with the zoom, and reports taps and hovers.
// It draws; it must not fetch data or hold the selection or filters (it is told them), nor decide which items travel (it is given a plan).
import type { Silo } from "../../api/generated/Silo";
import { Application, Container } from "pixi.js";
import type { FilteredItem } from "../dimming";
import { detailLevel, settledPixelsPerTile } from "../layout/detailLevel";
import type { FactoryLayout } from "../layout/factoryLayout";
import type { FloorLayout } from "../layout/floorLayout";
import type { ItemLayout } from "../layout/line/lineLayout";
import { type FloorHit, hitTest } from "../layout/hitTest";
import { factoryFrame, initialFrame, wholeFrame } from "../layout/initialFrame";
import type { Rect } from "../layout/geometry";
import type { ReloadPlan, Travel } from "../travel/travelPlan";
import { Arm } from "./Arm";
import { Belt, type BeltTextures, createBeltTextures } from "./Belt";
import { BeltCorner } from "./BeltCorner";
import { BeltTee } from "./BeltTee";
import { Camera } from "./Camera";
import { Chest } from "./Chest";
import { Defence, DEFENCE_APRON } from "./Defence";
import { DetailLevel } from "./DetailLevel";
import { FloorTiles } from "./FloorTiles";
import { floorColour, TILE } from "./floorPalette";
import { createItemTextures, destroyItemTextures, Item, type ItemTextures } from "./Item";
import { ItemTooltip } from "./ItemTooltip";
import { ItemTravel } from "./ItemTravel";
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
import { TrainPlatform } from "./TrainPlatform";

/** What is selected on the floor: a station (and maybe one of its items), a storage, a silo, spilled items or an ore patch; the same shape as a tap's hit. */
export type FloorSelection = FloorHit;

/** What shows an outline under the pointer. */
type Hoverable = Machine | StorageTank | RocketSilo | TrainPlatform | Spill | ParkedTank | OrePatch;

/** Screen pixels around a tap that still reach a target, so small items stay tappable by a finger. */
const TOUCH_REACH = 14;
const MOUSE_REACH = 4;
const SMALL_NAME = 15;
const LARGE_NAME = 30;
const GROUP_NAME = 22;

const stationKey = (layout: { lineKey: string; step: { label: string } }) => `${layout.lineKey}|${layout.step.label}`;

export class FloorScene {
  private readonly world = new Container();
  private readonly tilesLayer = new Container();
  private readonly defenceLayer = new Container();
  private readonly railLayer = new Container();
  private readonly beltLayer = new Container();
  private readonly chestLayer = new Container();
  private readonly machineLayer = new Container();
  private readonly itemLayer = new Container();
  private readonly armLayer = new Container();
  private readonly nameLayer = new Container();
  private readonly travelLayer = new Container();
  private readonly simplifiedLayer = new Container();
  private readonly camera: Camera;
  private readonly beltTextures: BeltTextures;
  private readonly itemTextures: ItemTextures;
  private readonly travel: ItemTravel;
  private readonly detail: DetailLevel;
  private readonly tooltip = new ItemTooltip();
  private readonly resizeObserver: ResizeObserver;
  private readonly reducedMotion = window.matchMedia("(prefers-reduced-motion: reduce)");
  private readonly onMotionChange = () => this.settle();
  private layout: FloorLayout | null = null;
  private tiles: FloorTiles | null = null;
  private defence: Defence | null = null;
  private belts = new Map<string, Belt>();
  private corners = new Map<string, BeltCorner>();
  private tees = new Map<string, BeltTee>();
  private mergers = new Map<string, Merger>();
  private chests = new Map<string, Chest>();
  private silos = new Map<string, RocketSilo | TrainPlatform>();
  private railway: Railway | null = null;
  private groupNames = new Map<string, LineName>();
  private factoryNames = new Map<string, LineName>();
  private spills = new Map<string, Spill>();
  private parkedTanks = new Map<string, ParkedTank>();
  private ores = new Map<string, OrePatch>();
  private tanks = new Map<string, StorageTank>();
  private machines = new Map<string, Machine>();
  private arms = new Map<string, Arm>();
  private blocks = new Map<string, StationBlock>();
  private smallNames = new Map<string, LineName>();
  private largeNames = new Map<string, LineName>();
  private items = new Map<number, Item>();
  private readonly spareItems: Item[] = [];
  /** Flat lists of what moves, rebuilt on each reload so the ticker walks arrays without allocating. */
  private beltList: Belt[] = [];
  private cornerList: BeltCorner[] = [];
  private mergerList: Merger[] = [];
  private machineList: Machine[] = [];
  private armList: Arm[] = [];
  private tankList: StorageTank[] = [];
  private viewWidth: number;
  private viewHeight: number;
  private fittedTo: "initial" | "all" | FactoryLayout["kind"] = "initial";
  private selection: FloorSelection | null = null;
  private dimmed: (item: FilteredItem) => boolean = () => false;
  private matched: (items: FilteredItem[]) => number | null = () => null;
  private loaded: (silo: Silo) => number | null = () => null;
  private releasedCount: number | null = null;
  private hovered: Hoverable | null = null;
  private seconds = 0;
  /** Milliseconds spent in the ticker's work per frame, smoothed; for the stress measurement. */
  private workMs = 0;
  private frames = 0;

  private constructor(
    private readonly app: Application,
    private readonly host: HTMLElement,
    private readonly onSelect: (hit: FloorHit | null) => void,
  ) {
    this.viewWidth = host.clientWidth;
    this.viewHeight = host.clientHeight;
    this.beltTextures = createBeltTextures(app.renderer);
    this.itemTextures = createItemTextures(app.renderer);
    this.world.addChild(
      this.tilesLayer,
      this.railLayer,
      this.defenceLayer,
      this.beltLayer,
      this.chestLayer,
      this.machineLayer,
      this.itemLayer,
      this.armLayer,
      this.nameLayer,
      this.travelLayer,
      this.simplifiedLayer,
    );
    app.stage.addChild(this.world, this.tooltip);
    this.detail = new DetailLevel([this.machineLayer, this.itemLayer, this.armLayer, this.nameLayer, this.travelLayer], [this.simplifiedLayer]);
    this.travel = new ItemTravel(
      this.travelLayer,
      (item) => {
        this.itemLayer.addChild(item);
        item.place();
      },
      (item) => this.putAway(item),
    );
    this.camera = new Camera(
      this.world,
      app.canvas,
      (screen, pointerType) => this.tap(screen, pointerType),
      (screen) => this.hover(screen),
      () => {
        this.travel.finishAll();
        this.tooltip.hide();
      },
    );
    app.ticker.add((ticker) => this.animate(ticker.deltaMS));
    this.reducedMotion.addEventListener("change", this.onMotionChange);
    this.resizeObserver = new ResizeObserver(() => this.resize());
    this.resizeObserver.observe(host);
  }

  static async create(host: HTMLElement, onSelect: (hit: FloorHit | null) => void): Promise<FloorScene> {
    const app = new Application();
    await app.init({
      width: Math.max(1, host.clientWidth),
      height: Math.max(1, host.clientHeight),
      background: floorColour.ground,
      antialias: true,
      autoDensity: true,
      resolution: window.devicePixelRatio || 1,
      preference: "webgl",
    });
    app.canvas.style.display = "block";
    app.canvas.style.touchAction = "none";
    host.appendChild(app.canvas);
    return new FloorScene(app, host, onSelect);
  }

  private get motion(): boolean {
    return !this.reducedMotion.matches;
  }

  private animate(deltaMs: number): void {
    const started = performance.now();
    this.camera.advance(deltaMs);
    this.detail.apply(this.camera.scale * TILE);
    for (let index = 0; index < this.tankList.length; index += 1) {
      this.tankList[index]!.setDetail(this.detail.current);
    }
    if (this.tooltip.visible && this.detail.current < 0.5) {
      this.tooltip.hide();
    }
    if (this.motion) {
      this.seconds += deltaMs / 1000;
      const seconds = this.seconds;
      for (let index = 0; index < this.beltList.length; index += 1) {
        this.beltList[index]!.advance(deltaMs);
      }
      for (let index = 0; index < this.cornerList.length; index += 1) {
        this.cornerList[index]!.advance(deltaMs);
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
      for (let index = 0; index < this.tankList.length; index += 1) {
        this.tankList[index]!.animate(deltaMs);
      }
      if (this.railway) {
        this.railway.animate(seconds);
        this.defence?.setGates(this.railway.gateOpenings());
      }
      this.travel.advance(deltaMs);
      this.defence?.advance(deltaMs);
    }
    this.workMs = this.workMs * 0.95 + (performance.now() - started) * 0.05;
    this.frames += 1;
  }

  /** Motion was turned off: finish travels, stop machines and arms where they rest. */
  private settle(): void {
    if (this.motion) {
      return;
    }
    this.travel.finishAll();
    this.defence?.rest();
    for (const machine of this.machineList) {
      machine.rest();
    }
    for (const arm of this.armList) {
      arm.rest();
    }
    for (const tank of this.tankList) {
      tank.rest();
    }
    this.railway?.rest();
    this.defence?.setGates([]);
  }

  private resize(): void {
    const width = this.host.clientWidth;
    const height = this.host.clientHeight;
    if (width === 0 || height === 0 || (width === this.viewWidth && height === this.viewHeight)) {
      return;
    }
    this.app.renderer.resize(width, height);
    const oldWidth = this.viewWidth;
    const oldHeight = this.viewHeight;
    this.viewWidth = width;
    this.viewHeight = height;
    if (this.camera.fitted) {
      this.frame(this.fittedTo);
    } else {
      this.camera.resized(oldWidth, oldHeight, width, height);
    }
  }

  private worldPoint(screen: { x: number; y: number }): { x: number; y: number } {
    const world = this.camera.screenToWorld(screen);
    return { x: world.x / TILE, y: world.y / TILE };
  }

  private tap(screen: { x: number; y: number }, pointerType: string): void {
    if (!this.layout) {
      return;
    }
    const reach = (pointerType === "mouse" ? MOUSE_REACH : TOUCH_REACH) / this.camera.scale / TILE;
    this.onSelect(hitTest(this.layout, this.worldPoint(screen), Math.min(reach, 0.6), this.detail.current >= 0.5));
  }

  private hover(screen: { x: number; y: number } | null): void {
    const detailed = this.detail.current >= 0.5;
    const hit = screen && this.layout ? hitTest(this.layout, this.worldPoint(screen), MOUSE_REACH / this.camera.scale / TILE, detailed) : null;
    let target: Hoverable | null = null;
    if (hit?.kind === "station") {
      target = this.machines.get(`${hit.lineKey}|${hit.stepLabel}`) ?? null;
    } else if (hit?.kind === "storage") {
      target = this.tanks.get(hit.lineKey) ?? null;
    } else if (hit?.kind === "silo") {
      target = this.siloOf(hit.lineKey) ?? null;
    } else if (hit?.kind === "spill") {
      target = this.spills.get(hit.lineKey) ?? null;
    } else if (hit?.kind === "parked") {
      target = this.parkedTanks.get(`${hit.lineKey}|${hit.label}`) ?? null;
    } else if (hit?.kind === "ore") {
      target = this.ores.get(hit.name) ?? null;
    }
    if (target !== this.hovered) {
      this.hovered?.setHovered(false);
      target?.setHovered(true);
      this.hovered = target;
    }
    const item = hit?.kind === "station" && hit.workItemId !== null ? this.items.get(hit.workItemId) : undefined;
    if (screen && item) {
      this.tooltip.show(item.layout.item, screen.x, screen.y, this.viewWidth, this.viewHeight);
    } else {
      this.tooltip.hide();
    }
    this.app.canvas.style.cursor = hit ? "pointer" : "";
  }

  /**
   * Replaces what is drawn, reusing what can be reused; frames the view the first time.
   * `plan` says which items travel (the first-load slide, or the trips after a reload); null places every item at once.
   */
  show(layout: FloorLayout, plan: ReloadPlan | null): void {
    const first = this.layout === null;
    this.layout = layout;
    this.travel.finishAll();

    if (this.tiles) {
      this.tiles.update(layout);
    } else {
      this.tiles = new FloorTiles(this.app.renderer, layout);
      this.tilesLayer.addChild(this.tiles);
    }
    if (this.defence) {
      this.defence.update(layout);
    } else {
      this.defence = this.defenceLayer.addChild(new Defence(layout));
    }

    this.belts = reuseByKey(
      this.belts,
      layout.belts,
      (belt) => `${belt.lineKey}|${belt.stepLabel ?? belt.flow}`,
      (belt) => this.beltLayer.addChild(new Belt(belt, this.beltTextures)),
      (drawn, belt) => drawn.update(belt),
    );
    const junctionKey = (junction: { lineKey: string; rect: Rect }) => `${junction.lineKey}|${junction.rect.y}`;
    this.corners = reuseByKey(
      this.corners,
      layout.junctions.filter((junction) => junction.kind === "corner"),
      junctionKey,
      (junction) => this.beltLayer.addChild(new BeltCorner(junction)),
      (drawn, junction) => drawn.update(junction),
    );
    this.tees = reuseByKey(
      this.tees,
      layout.junctions.filter((junction) => junction.kind === "tee"),
      junctionKey,
      (junction) => this.beltLayer.addChild(new BeltTee(junction)),
      (drawn, junction) => drawn.update(junction),
    );
    this.mergers = reuseByKey(
      this.mergers,
      layout.mergers,
      (merger) => merger.intoLineKey,
      (merger) => this.beltLayer.addChild(new Merger(merger)),
      (drawn, merger) => drawn.update(merger),
    );
    this.chests = reuseByKey(
      this.chests,
      layout.chests,
      (chest) => `${chest.lineKey}|${chest.exitLabel}`,
      (chest) => this.chestLayer.addChild(new Chest(chest)),
      (drawn, chest) => drawn.update(chest),
    );
    this.silos = reuseByKey(
      this.silos,
      layout.silos,
      (silo) => `${silo.lineKey}|${silo.vehicle}`,
      (silo) => this.chestLayer.addChild(silo.vehicle === "train" ? new TrainPlatform(silo) : new RocketSilo(silo)),
      (drawn, silo) => drawn.update(silo),
    );
    if (layout.tracks.length === 0) {
      this.railway?.destroy({ children: true });
      this.railway = null;
    } else if (this.railway) {
      this.railway.update(layout);
    } else {
      this.railway = this.railLayer.addChild(new Railway(layout));
    }
    this.spills = reuseByKey(
      this.spills,
      layout.spills,
      (spill) => spill.lineKey,
      (spill) => this.chestLayer.addChild(new Spill(spill)),
      (drawn, spill) => drawn.update(spill),
    );
    this.parkedTanks = reuseByKey(
      this.parkedTanks,
      layout.parkedTanks,
      (tank) => `${tank.lineKey}|${tank.label}`,
      (tank) => this.chestLayer.addChild(new ParkedTank(tank)),
      (drawn, tank) => drawn.update(tank),
    );
    this.ores = reuseByKey(
      this.ores,
      layout.ores,
      (ore) => ore.patch.name,
      (ore) => this.chestLayer.addChild(new OrePatch(ore)),
      (drawn, ore) => drawn.update(ore),
    );
    this.tanks = reuseByKey(
      this.tanks,
      layout.storages,
      (storage) => storage.lineKey,
      (storage) => this.chestLayer.addChild(new StorageTank(storage)),
      (drawn, storage) => drawn.update(storage),
    );
    this.machines = reuseByKey(
      this.machines,
      layout.stations,
      stationKey,
      (station) => this.machineLayer.addChild(new Machine(station)),
      (drawn, station) => drawn.update(station),
    );
    this.arms = reuseByKey(
      this.arms,
      layout.stations,
      stationKey,
      (station) => this.armLayer.addChild(new Arm(station)),
      (drawn, station) => drawn.update(station),
    );
    this.blocks = reuseByKey(
      this.blocks,
      layout.stations,
      stationKey,
      (station) => this.simplifiedLayer.addChild(new StationBlock(station)),
      (drawn, station) => drawn.update(station),
    );
    // A column has no loader arm: its belt comes down onto the station.
    const columnKeys = new Set(layout.columns.map((column) => column.lineKey));
    for (const [key, arm] of this.arms) {
      arm.visible = !columnKeys.has(key.split("|")[0]!);
    }
    this.groupNames = reuseByKey(
      this.groupNames,
      layout.groups,
      (group) => group.name,
      (group) =>
        this.chestLayer.addChild(
          new LineName({ lineKey: group.name, text: group.name, at: group.nameAt }, GROUP_NAME, group.rect.w - 0.8),
        ),
      (drawn, group) =>
        drawn.update({ lineKey: group.name, text: group.name, at: group.nameAt }, group.rect.w - 0.8),
    );
    // A factory's name is written above its top wall, at its left.
    const factoryName = ({ kind, name, rect }: FactoryLayout) => ({ lineKey: kind, text: name, at: { x: rect.x, y: rect.y - 1 } });
    this.factoryNames = reuseByKey(
      this.factoryNames,
      layout.factories,
      (factory) => factory.kind,
      (factory) => this.chestLayer.addChild(new LineName(factoryName(factory), GROUP_NAME, factory.rect.w)),
      (drawn, factory) => drawn.update(factoryName(factory), factory.rect.w),
    );
    const rowWidth = (lineKey: string) => {
      if (columnKeys.has(lineKey)) {
        return 5;
      }
      const row = layout.rows.find((candidate) => candidate.lineKey === lineKey);
      return row ? row.endX - row.startX - 0.6 : 8;
    };
    this.smallNames = reuseByKey(
      this.smallNames,
      layout.lineNames,
      (name) => name.lineKey,
      (name) => this.nameLayer.addChild(new LineName(name, SMALL_NAME, rowWidth(name.lineKey))),
      (drawn, name) => drawn.update(name, rowWidth(name.lineKey)),
    );
    this.largeNames = reuseByKey(
      this.largeNames,
      layout.lineNames,
      (name) => name.lineKey,
      (name) => this.simplifiedLayer.addChild(new LineName(name, LARGE_NAME, rowWidth(name.lineKey))),
      (drawn, name) => drawn.update(name, rowWidth(name.lineKey)),
    );
    this.beltList = [...this.belts.values()];
    this.cornerList = [...this.corners.values()];
    this.mergerList = [...this.mergers.values()];
    this.machineList = [...this.machines.values()];
    this.armList = [...this.arms.values()];
    this.tankList = [...this.tanks.values()];
    const drawn: unknown[] = [...this.machineList, ...this.tankList, ...this.silos.values(), ...this.spills.values(), ...this.parkedTanks.values(), ...this.ores.values()];
    if (this.hovered && !drawn.includes(this.hovered)) {
      this.hovered = null;
    }
    this.tooltip.hide();

    this.showItems(layout, plan);
    this.applySelection();
    this.applyDimming();
    this.applyReleasedCount();
    if (!this.motion) {
      this.settle();
    }
    if (first) {
      this.frame("initial");
    }
  }

  private showItems(layout: FloorLayout, plan: ReloadPlan | null): void {
    const travels = new Map<number, Travel>((this.motion && plan ? plan.travels : []).map((travel) => [travel.workItemId, travel]));
    const next = new Map<number, Item>();
    for (const placed of layout.items) {
      const id = placed.item.work_item_id;
      const item = this.items.get(id) ?? this.takeItem(placed);
      this.items.delete(id);
      item.update(placed);
      next.set(id, item);
      const travel = travels.get(id);
      if (travel) {
        this.travel.send(item, travel);
      } else {
        this.itemLayer.addChild(item);
        item.place();
      }
    }
    for (const [id, item] of this.items) {
      const travel = travels.get(id);
      if (travel?.leaves) {
        this.travel.send(item, travel);
      } else {
        this.putAway(item);
      }
    }
    this.items = next;
  }

  private takeItem(placed: ItemLayout): Item {
    const spare = this.spareItems.pop();
    if (spare) {
      spare.update(placed);
      return spare;
    }
    return new Item(placed, this.itemTextures);
  }

  /** An item no longer on the floor is hidden and kept for reuse. */
  private putAway(item: Item): void {
    item.visible = false;
    item.setHighlighted(false);
    this.itemLayer.addChild(item);
    this.spareItems.push(item);
  }

  setSelection(selection: FloorSelection | null): void {
    this.selection = selection;
    this.applySelection();
  }

  /**
   * `dimmed` says which items do not match the filters. `matched` counts the items of a place that match them and `loaded` those of
   * the rocket a silo is loading; both give null when the place shows its own total.
   */
  setDimming(dimmed: (item: FilteredItem) => boolean, matched: (items: FilteredItem[]) => number | null, loaded: (silo: Silo) => number | null): void {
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
    const selection = this.selection;
    const selected = (layout: { lineKey: string; step: { label: string } }) =>
      selection?.kind === "station" && layout.lineKey === selection.lineKey && layout.step.label === selection.stepLabel;
    for (const machine of this.machines.values()) {
      machine.setSelected(selected(machine.layout));
    }
    for (const block of this.blocks.values()) {
      block.setSelected(selected(block.layout));
    }
    for (const tank of this.tanks.values()) {
      tank.setSelected(selection?.kind === "storage" && selection.lineKey === tank.layout.lineKey);
    }
    for (const silo of this.silos.values()) {
      silo.setSelected(selection?.kind === "silo" && selection.lineKey === silo.layout.lineKey);
    }
    for (const spill of this.spills.values()) {
      spill.setSelected(selection?.kind === "spill" && selection.lineKey === spill.layout.lineKey);
    }
    for (const tank of this.parkedTanks.values()) {
      tank.setSelected(selection?.kind === "parked" && selection.lineKey === tank.layout.lineKey && selection.label === tank.layout.label);
    }
    for (const ore of this.ores.values()) {
      ore.setSelected(selection?.kind === "ore" && selection.name === ore.layout.patch.name);
    }
    for (const item of this.items.values()) {
      item.setHighlighted(selection?.kind === "station" && selection.workItemId === item.layout.item.work_item_id);
    }
  }

  private applyDimming(): void {
    for (const item of this.items.values()) {
      item.setDimmed(this.dimmed(item.layout.item));
    }
    for (const tank of this.tanks.values()) {
      tank.setMatched(this.matched(tank.layout.storage.items));
    }
    for (const block of this.blocks.values()) {
      block.setMatched(this.matched(block.layout.station.items));
    }
    for (const spill of this.spills.values()) {
      spill.setMatched(this.matched(spill.layout.items));
    }
    for (const tank of this.parkedTanks.values()) {
      tank.setMatched(this.matched(tank.layout.items));
    }
    for (const ore of this.ores.values()) {
      ore.setMatched(this.matched(ore.layout.patch.items));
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
   * Fits the view to the whole floor, to one factory, or to the opening frame (the main factory when the floor has several;
   * on a phone, the floor's height around its most troubled station). Gliding there is for the user's own moves, never with
   * reduced motion.
   */
  private frame(to: "initial" | "all" | FactoryLayout["kind"], glide = false): void {
    const layout = this.layout;
    if (!layout) {
      return;
    }
    this.fittedTo = to;
    const padding = 12;
    const room = (box: Rect) =>
      Math.min((this.viewWidth - 2 * padding) / (box.w * TILE), (this.viewHeight - 2 * padding) / (box.h * TILE));
    const all = wholeFrame(layout);
    this.camera.setMinScale(Math.min(room(all) * 0.35, 1));
    let box = all;
    if (to === "initial") {
      box = initialFrame(layout, this.viewWidth, this.viewHeight);
      // A floor opened whole is framed with the ground around it, where the turrets fight.
      if (box.w === layout.width && box.h === layout.height) {
        box = { x: -DEFENCE_APRON, y: -DEFENCE_APRON, w: box.w + 2 * DEFENCE_APRON, h: box.h + 2 * DEFENCE_APRON };
      }
    } else if (to !== "all") {
      box = factoryFrame(layout, to) ?? all;
    }
    const scale = settledPixelsPerTile(room(box) * TILE) / TILE;
    const world = { x: box.x * TILE, y: box.y * TILE, width: box.w * TILE, height: box.h * TILE };
    this.camera.fit(world, this.viewWidth, this.viewHeight, padding, scale, glide && this.motion);
  }

  fitAll(): void {
    this.frame("all", true);
  }

  fitFactory(kind: FactoryLayout["kind"]): void {
    this.frame(kind, true);
  }

  /** The silo or platform drawn for a line. */
  private siloOf(lineKey: string): RocketSilo | TrainPlatform | undefined {
    return this.silos.get(`${lineKey}|rocket`) ?? this.silos.get(`${lineKey}|train`);
  }

  /** What is drawn for a selection; undefined when it is no longer on the floor. */
  private drawnFor(selection: FloorSelection): Hoverable | undefined {
    switch (selection.kind) {
      case "station":
        return this.machines.get(`${selection.lineKey}|${selection.stepLabel}`);
      case "storage":
        return this.tanks.get(selection.lineKey);
      case "silo":
        return this.siloOf(selection.lineKey);
      case "spill":
        return this.spills.get(selection.lineKey);
      case "parked":
        return this.parkedTanks.get(`${selection.lineKey}|${selection.label}`);
      case "ore":
        return this.ores.get(selection.name);
    }
  }

  /** Pans so what is selected is in view, when it is not. */
  reveal(selection: FloorSelection): void {
    const drawn = this.drawnFor(selection);
    if (drawn) {
      const { rect } = drawn.layout;
      this.camera.reveal({ x: rect.x * TILE, y: (rect.y - 1) * TILE, width: rect.w * TILE, height: (rect.h + 1.5) * TILE }, this.viewWidth, this.viewHeight);
    }
  }

  /** Where the station's body is on screen, in CSS pixels from the canvas' top-left; for scripted checks. */
  stationScreenCentre(lineKey: string, stepLabel: string): { x: number; y: number } | null {
    const machine = this.machines.get(`${lineKey}|${stepLabel}`);
    if (!machine) {
      return null;
    }
    const { rect } = machine.layout;
    return this.camera.worldToScreen({ x: (rect.x + rect.w / 2) * TILE, y: (rect.y + 0.4) * TILE });
  }

  /** Where the line's storage tank is on screen, in CSS pixels from the canvas' top-left; for scripted checks. */
  storageScreenCentre(lineKey: string): { x: number; y: number } | null {
    const tank = this.tanks.get(lineKey);
    if (!tank) {
      return null;
    }
    const { rect } = tank.layout;
    return this.camera.worldToScreen({ x: (rect.x + rect.w / 2) * TILE, y: (rect.y + rect.h / 2) * TILE });
  }

  /** Centres the view on a point of the floor (in tiles) at `pixelsPerTile`; for scripted checks. */
  lookAt(x: number, y: number, pixelsPerTile: number): void {
    this.tooltip.hide();
    this.camera.lookAt({ x: x * TILE, y: y * TILE }, pixelsPerTile / TILE, this.viewWidth, this.viewHeight);
  }

  /** For scripted checks: the zoom level, whether items travel, and the ticker's smoothed work per frame. */
  stats(): { detail: number; travelling: boolean; workMs: number; frames: number; items: number } {
    return {
      detail: detailLevel(this.camera.scale * TILE),
      travelling: this.travel.travelling,
      workMs: this.workMs,
      frames: this.frames,
      items: this.items.size,
    };
  }

  destroy(): void {
    this.resizeObserver.disconnect();
    this.reducedMotion.removeEventListener("change", this.onMotionChange);
    this.camera.destroy();
    this.app.destroy(true, { children: true });
    this.beltTextures.moving.destroy(true);
    this.beltTextures.stopped.destroy(true);
    destroyItemTextures(this.itemTextures);
  }
}
