// The view onto the floor: pan by dragging, zoom by wheel or pinch, fit a box (at once or gliding to it), and tell taps apart from drags; reports a resting mouse for hover.
// It moves and scales the world container; it knows nothing of what the world holds.
import type { Container } from "pixi.js";
import type { Point, Size } from "../layout/geometry";
import { cubicEasedShare } from "./cubicEasedShare";

export interface Box {
  x: number;
  y: number;
  width: number;
  height: number;
}

/** A pointer that moved less than this (in screen pixels) between down and up made a tap. */
const TAP_SLOP_DISTANCE: number = 8;
const MAX_SCALE: number = 4;
/** The farthest the user can zoom out until the size of the floor is known. */
const MIN_SCALE_BEFORE_FIRST_FLOOR: number = 0.1;
const PINCH_POINTER_COUNT: number = 2;

/** The browser's `deltaMode` of a wheel that counts in lines of text, not in pixels. */
const WHEEL_DELTA_MODE_LINE: number = 1;
/** In pixels. */
const WHEEL_LINE_HEIGHT: number = 16;
/** One pixel of wheel multiplies the scale by e to the power of this. */
const WHEEL_ZOOM_PER_PIXEL: number = 0.0015;

const GLIDE_MS: number = 800;

/** How far a revealed box is kept from the edges of the view, in screen pixels. */
const REVEAL_MARGIN: number = 24;

/** How far apart two fingers were when they came down, in screen pixels, and the scale then. */
interface Pinch {
  distance: number;
  scale: number;
}

/** What the middle of the view shows: a point of the world, at a scale. */
interface Sight {
  x: number;
  y: number;
  scale: number;
}

/** The view moving from one sight to another. */
interface Glide {
  fromSight: Sight;
  toSight: Sight;
  viewSize: Size;
  elapsedMs: number;
}

/** What a camera moves, what it listens to, and whom it tells. */
interface CameraSetup {
  world: Container;
  element: HTMLElement;
  onTap: (screen: Point, pointerType: string) => void;
  /** A mouse moving with no button pressed, or null when it left or started dragging. */
  onHover: (screen: Point | null) => void;
  /** Any press or wheel turn: the user is taking over the view. */
  onInteract: () => void;
}

export class Camera {
  private readonly pointers: Map<number, Point> = new Map();
  private pressStart: Point | null = null;
  private dragged: boolean = false;
  private pinch: Pinch | null = null;
  private minScale: number = MIN_SCALE_BEFORE_FIRST_FLOOR;
  private gliding: Glide | null = null;
  /** True while the view is as `fit` left it, so it can be fitted again when the view changes size. */
  fitted: boolean = false;
  private readonly listeners: [keyof HTMLElementEventMap, (event: never) => void][] = [];

  private readonly world: Container;
  private readonly element: HTMLElement;
  private readonly onTap: CameraSetup["onTap"];
  private readonly onHover: CameraSetup["onHover"];
  private readonly onInteract: CameraSetup["onInteract"];

  constructor({ world, element, onTap, onHover, onInteract }: CameraSetup) {
    this.world = world;
    this.element = element;
    this.onTap = onTap;
    this.onHover = onHover;
    this.onInteract = onInteract;
    this.listen("pointerdown", (event: PointerEvent) => this.down(event));
    this.listen("pointermove", (event: PointerEvent) => this.move(event));
    this.listen("pointerleave", () => this.onHover(null));
    this.listen("pointerup", (event: PointerEvent) => this.up(event, { completed: true }));
    this.listen("pointercancel", (event: PointerEvent) => this.up(event, { completed: false }));
    this.listen("wheel", (event: WheelEvent) => this.wheel(event));
  }

  private listen<K extends keyof HTMLElementEventMap>(type: K, handler: (event: HTMLElementEventMap[K]) => void): void {
    const options: AddEventListenerOptions | undefined = type === "wheel" ? { passive: false } : undefined;
    this.element.addEventListener(type, handler as EventListener, options);
    this.listeners.push([type, handler as (event: never) => void]);
  }

  get scale(): number {
    return this.world.scale.x;
  }

  private local(event: PointerEvent | WheelEvent): Point {
    const bounds: DOMRect = this.element.getBoundingClientRect();
    return { x: event.clientX - bounds.left, y: event.clientY - bounds.top };
  }

  screenToWorld(screen: Point): Point {
    return { x: (screen.x - this.world.x) / this.scale, y: (screen.y - this.world.y) / this.scale };
  }

  worldToScreen(world: Point): Point {
    return { x: world.x * this.scale + this.world.x, y: world.y * this.scale + this.world.y };
  }

  /** Zooms to `scale`, keeping the world point under `screen` where it is. */
  private zoomAt(scale: number, screen: Point): void {
    const clampedScale: number = Math.min(MAX_SCALE, Math.max(this.minScale, scale));
    const anchor: Point = this.screenToWorld(screen);
    this.world.scale.set(clampedScale);
    this.world.position.set(screen.x - anchor.x * clampedScale, screen.y - anchor.y * clampedScale);
  }

  private down(event: PointerEvent): void {
    this.stop();
    this.onInteract();
    this.onHover(null);
    this.element.setPointerCapture(event.pointerId);
    this.pointers.set(event.pointerId, this.local(event));
    if (this.pointers.size === 1) {
      this.pressStart = this.local(event);
      this.dragged = false;
    } else if (this.pointers.size === PINCH_POINTER_COUNT) {
      const [a, b]: [Point, Point] = [...this.pointers.values()] as [Point, Point];
      this.pinch = { distance: Math.hypot(a.x - b.x, a.y - b.y), scale: this.scale };
      this.dragged = true;
      this.fitted = false;
    }
  }

  private move(event: PointerEvent): void {
    const previous: Point | undefined = this.pointers.get(event.pointerId);
    if (!previous) {
      if (event.pointerType === "mouse") {
        this.onHover(this.local(event));
      }
      return;
    }
    const current: Point = this.local(event);
    if (this.pointers.size >= PINCH_POINTER_COUNT && this.pinch) {
      this.pinchTo(event.pointerId, { current, pinch: this.pinch });
    } else {
      this.dragTo(event.pointerId, { previous, current });
    }
  }

  /** Two fingers: the view follows their middle and zooms with their distance. */
  private pinchTo(pointerId: number, { current, pinch }: { current: Point; pinch: Pinch }): void {
    const before: [Point, Point] = [...this.pointers.values()] as [Point, Point];
    const midBefore: Point = { x: (before[0].x + before[1].x) / 2, y: (before[0].y + before[1].y) / 2 };
    this.pointers.set(pointerId, current);
    const [a, b]: [Point, Point] = [...this.pointers.values()] as [Point, Point];
    const midAfter: Point = { x: (a.x + b.x) / 2, y: (a.y + b.y) / 2 };
    this.fitted = false;
    this.world.x += midAfter.x - midBefore.x;
    this.world.y += midAfter.y - midBefore.y;
    const distance: number = Math.hypot(a.x - b.x, a.y - b.y);
    if (pinch.distance > 0) {
      this.zoomAt((pinch.scale * distance) / pinch.distance, midAfter);
    }
  }

  private dragTo(pointerId: number, { previous, current }: { previous: Point; current: Point }): void {
    this.pointers.set(pointerId, current);
    this.world.x += current.x - previous.x;
    this.world.y += current.y - previous.y;
    if (this.pressStart && Math.hypot(current.x - this.pressStart.x, current.y - this.pressStart.y) > TAP_SLOP_DISTANCE) {
      this.dragged = true;
    }
  }

  private up(event: PointerEvent, { completed }: { completed: boolean }): void {
    if (!this.pointers.has(event.pointerId)) {
      return;
    }
    const wasOnly: boolean = this.pointers.size === 1;
    this.pointers.delete(event.pointerId);
    if (this.pointers.size < PINCH_POINTER_COUNT) {
      this.pinch = null;
    }
    if (wasOnly && completed && !this.dragged) {
      this.onTap(this.local(event), event.pointerType);
    }
    if (this.pointers.size === 0) {
      this.pressStart = null;
    }
  }

  private wheel(event: WheelEvent): void {
    event.preventDefault();
    this.stop();
    this.onInteract();
    this.fitted = false;
    const deltaUnitSize: number = event.deltaMode === WHEEL_DELTA_MODE_LINE ? WHEEL_LINE_HEIGHT : 1;
    this.zoomAt(this.scale * Math.exp(-event.deltaY * deltaUnitSize * WHEEL_ZOOM_PER_PIXEL), this.local(event));
  }

  /**
   * Shows the whole `box` (world pixels) centred in a view of `viewSize`, at `scale`; at once, or gliding
   * there from where the view is when `glide` is set.
   */
  fit({ box, viewSize, scale, glide }: { box: Box; viewSize: Size; scale: number; glide: boolean }): void {
    const toSight: Sight = {
      x: box.x + box.width / 2,
      y: box.y + box.height / 2,
      scale: Math.max(this.minScale, Math.min(scale, MAX_SCALE)),
    };
    this.fitted = true;
    if (!glide) {
      this.gliding = null;
      this.show(toSight, viewSize);
      return;
    }
    const fromSight: Sight = { ...this.screenToWorld({ x: viewSize.width / 2, y: viewSize.height / 2 }), scale: this.scale };
    this.gliding = { fromSight, toSight, viewSize, elapsedMs: 0 };
  }

  private show({ x, y, scale }: Sight, viewSize: Size): void {
    this.world.scale.set(scale);
    this.world.position.set(viewSize.width / 2 - x * scale, viewSize.height / 2 - y * scale);
  }

  /** Moves a glide on by `deltaMs`: eased, the zoom by equal ratios. */
  advance(deltaMs: number): void {
    if (!this.gliding) {
      return;
    }
    const { fromSight, toSight, viewSize }: Glide = this.gliding;
    this.gliding.elapsedMs += deltaMs;
    const share: number = Math.min(1, this.gliding.elapsedMs / GLIDE_MS);
    const easedShare: number = cubicEasedShare(share);
    this.show(
      {
        x: fromSight.x + (toSight.x - fromSight.x) * easedShare,
        y: fromSight.y + (toSight.y - fromSight.y) * easedShare,
        scale: fromSight.scale * Math.pow(toSight.scale / fromSight.scale, easedShare),
      },
      viewSize,
    );
    if (share === 1) {
      this.gliding = null;
    }
  }

  /** Ends a glide where it is: the view is then no longer a fitted one. */
  private stop(): void {
    if (this.gliding) {
      this.gliding = null;
      this.fitted = false;
    }
  }

  /** The farthest the user can zoom out. */
  setMinScale(scale: number): void {
    this.minScale = scale;
  }

  /** Centres the view on `centre` (world pixels) at `scale`. */
  lookAt(centre: Point, scale: number, viewSize: Size): void {
    this.stop();
    this.fitted = false;
    this.world.scale.set(Math.min(MAX_SCALE, Math.max(this.minScale, scale)));
    this.world.position.set(viewSize.width / 2 - centre.x * this.scale, viewSize.height / 2 - centre.y * this.scale);
  }

  /** Keeps the centre of the view on the same world point when the view changes size. */
  resized(previousViewSize: Size, viewSize: Size): void {
    this.world.x += (viewSize.width - previousViewSize.width) / 2;
    this.world.y += (viewSize.height - previousViewSize.height) / 2;
  }

  /** Pans (without zooming) so that `box` is in view, when it is not already. */
  reveal(box: Box, viewSize: Size, margin: number = REVEAL_MARGIN): void {
    this.stop();
    const topLeft: Point = this.worldToScreen({ x: box.x, y: box.y });
    const bottomRight: Point = this.worldToScreen({ x: box.x + box.width, y: box.y + box.height });
    const inView: boolean =
      topLeft.x >= margin && topLeft.y >= margin && bottomRight.x <= viewSize.width - margin && bottomRight.y <= viewSize.height - margin;
    if (inView) {
      return;
    }
    this.fitted = false;
    this.world.x += viewSize.width / 2 - (topLeft.x + bottomRight.x) / 2;
    this.world.y += viewSize.height / 2 - (topLeft.y + bottomRight.y) / 2;
  }

  destroy(): void {
    for (const [type, handler] of this.listeners) {
      this.element.removeEventListener(type, handler as EventListener);
    }
    this.listeners.length = 0;
  }
}
