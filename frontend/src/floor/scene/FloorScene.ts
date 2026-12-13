// The drawn floor: a Pixi application that assembles tiles, belts, machines, mergers, chests and items from a floor layout, and the camera over them.
// It draws and reports taps; it must not fetch data or hold the selection or filters (it is told them).
import { Application, Container } from "pixi.js";
import type { FloorItem } from "../../api/generated/FloorItem";
import type { FloorLayout } from "../layout/floorLayout";
import { type FloorHit, hitTest } from "../layout/hitTest";
import { Belt, type BeltTextures, createBeltTextures } from "./Belt";
import { Camera } from "./Camera";
import { Chest } from "./Chest";
import { FloorTiles } from "./FloorTiles";
import { floorColour, TILE } from "./floorPalette";
import { Item } from "./Item";
import { LineName } from "./LineName";
import { Machine } from "./Machine";
import { Merger } from "./Merger";

export interface FloorSelection {
  lineKey: string;
  stepLabel: string;
  workItemId: number | null;
}

/** Screen pixels around a tap that still reach a target, so small items stay tappable by a finger. */
const TOUCH_REACH = 14;
const MOUSE_REACH = 4;

export class FloorScene {
  private readonly world = new Container();
  private readonly camera: Camera;
  private readonly beltTextures: BeltTextures;
  private readonly resizeObserver: ResizeObserver;
  private readonly reducedMotion = window.matchMedia("(prefers-reduced-motion: reduce)");
  private layout: FloorLayout | null = null;
  private tiles: FloorTiles | null = null;
  private belts: Belt[] = [];
  private machines: Machine[] = [];
  private items: Item[] = [];
  private chests: Chest[] = [];
  private viewWidth: number;
  private viewHeight: number;
  private selection: FloorSelection | null = null;
  private dimmed: (item: FloorItem) => boolean = () => false;
  private releasedCount: number | null = null;

  private constructor(
    private readonly app: Application,
    private readonly host: HTMLElement,
    private readonly onSelect: (hit: FloorHit | null) => void,
  ) {
    this.viewWidth = host.clientWidth;
    this.viewHeight = host.clientHeight;
    this.beltTextures = createBeltTextures(app.renderer);
    app.stage.addChild(this.world);
    this.camera = new Camera(this.world, app.canvas, (screen, pointerType) => this.tap(screen, pointerType));
    app.ticker.add((ticker) => this.animate(ticker.deltaMS));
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

  private animate(deltaMs: number): void {
    if (this.reducedMotion.matches) {
      return;
    }
    for (const belt of this.belts) {
      belt.advance(deltaMs);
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
      this.fitAll();
    } else {
      this.camera.resized(oldWidth, oldHeight, width, height);
    }
  }

  private tap(screen: { x: number; y: number }, pointerType: string): void {
    if (!this.layout) {
      return;
    }
    const world = this.camera.screenToWorld(screen);
    const reach = (pointerType === "mouse" ? MOUSE_REACH : TOUCH_REACH) / this.camera.scale / TILE;
    this.onSelect(hitTest(this.layout, { x: world.x / TILE, y: world.y / TILE }, Math.min(reach, 0.6)));
  }

  /** Replaces what is drawn; fits the view the first time. */
  show(layout: FloorLayout): void {
    const first = this.layout === null;
    this.layout = layout;
    for (const child of this.world.removeChildren()) {
      child.destroy({ children: true });
    }

    this.tiles = new FloorTiles(this.app.renderer, layout.width, layout.height);
    const beltLayer = new Container();
    const structureLayer = new Container();
    const itemLayer = new Container();
    const nameLayer = new Container();
    this.world.addChild(this.tiles, beltLayer, structureLayer, itemLayer, nameLayer);

    this.belts = layout.belts.map((belt) => new Belt(belt, this.beltTextures));
    this.machines = layout.stations.map((station) => new Machine(station));
    this.chests = layout.chests.map((chest) => new Chest(chest));
    this.items = layout.items.map((item) => new Item(item));
    beltLayer.addChild(...this.belts);
    structureLayer.addChild(...layout.mergers.map((merger) => new Merger(merger)), ...this.chests, ...this.machines);
    if (this.items.length > 0) {
      itemLayer.addChild(...this.items);
    }
    nameLayer.addChild(...layout.lineNames.map((name) => new LineName(name)));

    this.applySelection();
    this.applyDimming();
    this.applyReleasedCount();
    if (first) {
      this.fitAll();
    }
  }

  setSelection(selection: FloorSelection | null): void {
    this.selection = selection;
    this.applySelection();
  }

  /** `dimmed` says which items do not match the filters. */
  setDimming(dimmed: (item: FloorItem) => boolean): void {
    this.dimmed = dimmed;
    this.applyDimming();
  }

  /** Overrides the count on the released chests (the selected feature's); null shows the layout's. */
  setReleasedCount(count: number | null): void {
    this.releasedCount = count;
    this.applyReleasedCount();
  }

  private applySelection(): void {
    const selection = this.selection;
    for (const machine of this.machines) {
      machine.setSelected(
        selection !== null && machine.layout.lineKey === selection.lineKey && machine.layout.step.label === selection.stepLabel,
      );
    }
    for (const item of this.items) {
      item.setHighlighted(selection?.workItemId === item.layout.item.work_item_id);
    }
  }

  private applyDimming(): void {
    for (const item of this.items) {
      item.setDimmed(this.dimmed(item.layout.item));
    }
  }

  private applyReleasedCount(): void {
    for (const chest of this.chests) {
      if (chest.layout.kind === "released") {
        chest.setCount(this.releasedCount ?? chest.layout.count);
      }
    }
  }

  fitAll(): void {
    if (!this.layout) {
      return;
    }
    this.camera.fit({ x: 0, y: 0, width: this.layout.width * TILE, height: this.layout.height * TILE }, this.viewWidth, this.viewHeight);
  }

  /** Pans so the station is in view, when it is not. */
  revealStation(lineKey: string, stepLabel: string): void {
    const machine = this.findMachine(lineKey, stepLabel);
    if (machine) {
      const { rect } = machine.layout;
      this.camera.reveal({ x: rect.x * TILE, y: (rect.y - 1) * TILE, width: rect.w * TILE, height: (rect.h + 1.5) * TILE }, this.viewWidth, this.viewHeight);
    }
  }

  /** Where the station's body is on screen, in CSS pixels from the canvas' top-left; for scripted checks. */
  stationScreenCentre(lineKey: string, stepLabel: string): { x: number; y: number } | null {
    const machine = this.findMachine(lineKey, stepLabel);
    if (!machine) {
      return null;
    }
    const { rect } = machine.layout;
    return this.camera.worldToScreen({ x: (rect.x + rect.w / 2) * TILE, y: (rect.y + 0.4) * TILE });
  }

  private findMachine(lineKey: string, stepLabel: string): Machine | undefined {
    return this.machines.find((machine) => machine.layout.lineKey === lineKey && machine.layout.step.label === stepLabel);
  }

  destroy(): void {
    this.resizeObserver.disconnect();
    this.camera.destroy();
    this.app.destroy(true, { children: true });
    this.beltTextures.moving.destroy(true);
    this.beltTextures.stopped.destroy(true);
  }
}
