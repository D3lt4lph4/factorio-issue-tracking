// The drawn floor: a Pixi application that assembles tiles, belts, junctions, mergers, chests, storage tanks, machines, arms and items from a floor layout,
// animates them on one ticker, runs the items' travels, switches between the detailed and simplified floor with the zoom, and reports taps and hovers.
// It draws; it must not fetch data or hold the selection or filters (it is told them), nor decide which items travel (it is given a plan).
import { Application, Container } from "pixi.js";
import type { FilteredItem } from "../dimming";
import { detailLevel, settledPixelsPerTile } from "../layout/detailLevel";
import type { FloorLayout, ItemLayout } from "../layout/floorLayout";
import { type FloorHit, hitTest } from "../layout/hitTest";
import { initialFrame } from "../layout/initialFrame";
import type { Rect } from "../layout/geometry";
import type { ReloadPlan, Travel } from "../travel/travelPlan";
import { Arm } from "./Arm";
import { Belt, type BeltTextures, createBeltTextures } from "./Belt";
import { BeltCorner } from "./BeltCorner";
import { BeltTee } from "./BeltTee";
import { Camera } from "./Camera";
import { Chest } from "./Chest";
import { DetailLevel } from "./DetailLevel";
import { FloorTiles } from "./FloorTiles";
import { floorColour, TILE } from "./floorPalette";
import { createItemTextures, destroyItemTextures, Item, type ItemTextures } from "./Item";
import { ItemTooltip } from "./ItemTooltip";
import { ItemTravel } from "./ItemTravel";
import { LineName } from "./LineName";
import { Machine } from "./Machine";
import { Merger } from "./Merger";
import { reuseByKey } from "./reuseByKey";
import { StationBlock } from "./StationBlock";
import { StorageTank } from "./StorageTank";

/** What is selected on the floor: a station (and maybe one of its items) or a storage; the same shape as a tap's hit. */
export type FloorSelection = FloorHit;

/** Screen pixels around a tap that still reach a target, so small items stay tappable by a finger. */
const TOUCH_REACH = 14;
const MOUSE_REACH = 4;
const SMALL_NAME = 15;
const LARGE_NAME = 30;

const stationKey = (layout: { lineKey: string; step: { label: string } }) => `${layout.lineKey}|${layout.step.label}`;

export class FloorScene {
  private readonly world = new Container();
  private readonly tilesLayer = new Container();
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
  private belts = new Map<string, Belt>();
  private corners = new Map<string, BeltCorner>();
  private tees = new Map<string, BeltTee>();
  private mergers = new Map<string, Merger>();
  private chests = new Map<string, Chest>();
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
  private fittedTo: "initial" | "all" = "initial";
  private selection: FloorSelection | null = null;
  private dimmed: (item: FilteredItem) => boolean = () => false;
  private filtering = false;
  private releasedCount: number | null = null;
  private hovered: Machine | StorageTank | null = null;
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
      this.travel.advance(deltaMs);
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
    for (const machine of this.machineList) {
      machine.rest();
    }
    for (const arm of this.armList) {
      arm.rest();
    }
    for (const tank of this.tankList) {
      tank.rest();
    }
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
    let target: Machine | StorageTank | null = null;
    if (hit?.kind === "station") {
      target = this.machines.get(`${hit.lineKey}|${hit.stepLabel}`) ?? null;
    } else if (hit?.kind === "storage") {
      target = this.tanks.get(hit.lineKey) ?? null;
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
      (chest) => `${chest.kind}|${chest.lineKey}|${chest.exitLabel ?? ""}`,
      (chest) => this.chestLayer.addChild(new Chest(chest)),
      (drawn, chest) => drawn.update(chest),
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
    const rowWidth = (lineKey: string) => {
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
    if (this.hovered && !(this.machineList as unknown[]).includes(this.hovered) && !(this.tankList as unknown[]).includes(this.hovered)) {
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

  /** `dimmed` says which items do not match the filters; `filtering` whether any filter is active (the tanks then say how many of theirs match). */
  setDimming(dimmed: (item: FilteredItem) => boolean, filtering: boolean): void {
    this.dimmed = dimmed;
    this.filtering = filtering;
    this.applyDimming();
  }

  /** Overrides the count on the released chest (the selected feature's) when the floor has a single one; null shows the layout's. */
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
    for (const item of this.items.values()) {
      item.setHighlighted(selection?.kind === "station" && selection.workItemId === item.layout.item.work_item_id);
    }
  }

  private applyDimming(): void {
    for (const item of this.items.values()) {
      item.setDimmed(this.dimmed(item.layout.item));
    }
    for (const tank of this.tanks.values()) {
      tank.setMatched(this.filtering ? tank.layout.storage.items.filter((item) => !this.dimmed(item)).length : null);
    }
  }

  private applyReleasedCount(): void {
    const released = [...this.chests.values()].filter((chest) => chest.layout.kind === "released");
    for (const chest of released) {
      chest.setCount(released.length === 1 && this.releasedCount !== null ? this.releasedCount : chest.layout.count);
    }
  }

  /** Fits the view to the whole floor, or to the opening frame (on a phone, the floor's height around its most troubled station). */
  private frame(to: "initial" | "all"): void {
    const layout = this.layout;
    if (!layout) {
      return;
    }
    this.fittedTo = to;
    const padding = 12;
    const room = (box: Rect) =>
      Math.min((this.viewWidth - 2 * padding) / (box.w * TILE), (this.viewHeight - 2 * padding) / (box.h * TILE));
    const whole: Rect = { x: 0, y: 0, w: layout.width, h: layout.height };
    this.camera.setMinScale(Math.min(room(whole) * 0.35, 1));
    const box = to === "all" ? whole : initialFrame(layout, this.viewWidth, this.viewHeight);
    const scale = settledPixelsPerTile(room(box) * TILE) / TILE;
    this.camera.fit({ x: box.x * TILE, y: box.y * TILE, width: box.w * TILE, height: box.h * TILE }, this.viewWidth, this.viewHeight, padding, scale);
  }

  fitAll(): void {
    this.frame("all");
  }

  /** Pans so the selected station or storage tank is in view, when it is not. */
  reveal(selection: FloorSelection): void {
    const drawn = selection.kind === "station" ? this.machines.get(`${selection.lineKey}|${selection.stepLabel}`) : this.tanks.get(selection.lineKey);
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
