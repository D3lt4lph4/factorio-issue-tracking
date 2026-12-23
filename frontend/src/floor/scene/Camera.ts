// The view onto the floor: pan by dragging, zoom by wheel or pinch, fit a box (at once or gliding to it), and tell taps apart from drags; reports a resting mouse for hover.
// It moves and scales the world container; it knows nothing of what the world holds.
import type { Container } from "pixi.js";

export interface Box {
  x: number;
  y: number;
  width: number;
  height: number;
}

/** A pointer that moved less than this (in screen pixels) between down and up made a tap. */
const TAP_SLOP = 8;
const MAX_SCALE = 4;
const GLIDE_MS = 800;

/** What the middle of the view shows: a point of the world, at a scale. */
interface Sight {
  x: number;
  y: number;
  scale: number;
}

export class Camera {
  private readonly pointers = new Map<number, { x: number; y: number }>();
  private pressStart: { x: number; y: number } | null = null;
  private dragged = false;
  private pinch: { distance: number; scale: number } | null = null;
  private minScale = 0.1;
  private gliding: { from: Sight; to: Sight; viewWidth: number; viewHeight: number; elapsed: number } | null = null;
  /** True while the view is as `fit` left it, so it can be fitted again when the view changes size. */
  fitted = false;
  private readonly listeners: [keyof HTMLElementEventMap, (event: never) => void][] = [];

  constructor(
    private readonly world: Container,
    private readonly element: HTMLElement,
    private readonly onTap: (screen: { x: number; y: number }, pointerType: string) => void,
    /** A mouse moving with no button pressed, or null when it left or started dragging. */
    private readonly onHover: (screen: { x: number; y: number } | null) => void,
    /** Any press or wheel turn: the user is taking over the view. */
    private readonly onInteract: () => void,
  ) {
    this.listen("pointerdown", (event: PointerEvent) => this.down(event));
    this.listen("pointermove", (event: PointerEvent) => this.move(event));
    this.listen("pointerleave", () => this.onHover(null));
    this.listen("pointerup", (event: PointerEvent) => this.up(event, true));
    this.listen("pointercancel", (event: PointerEvent) => this.up(event, false));
    this.listen("wheel", (event: WheelEvent) => this.wheel(event));
  }

  private listen<K extends keyof HTMLElementEventMap>(type: K, handler: (event: HTMLElementEventMap[K]) => void): void {
    const options = type === "wheel" ? { passive: false } : undefined;
    this.element.addEventListener(type, handler as EventListener, options);
    this.listeners.push([type, handler as (event: never) => void]);
  }

  get scale(): number {
    return this.world.scale.x;
  }

  private local(event: PointerEvent | WheelEvent): { x: number; y: number } {
    const bounds = this.element.getBoundingClientRect();
    return { x: event.clientX - bounds.left, y: event.clientY - bounds.top };
  }

  screenToWorld(screen: { x: number; y: number }): { x: number; y: number } {
    return { x: (screen.x - this.world.x) / this.scale, y: (screen.y - this.world.y) / this.scale };
  }

  worldToScreen(world: { x: number; y: number }): { x: number; y: number } {
    return { x: world.x * this.scale + this.world.x, y: world.y * this.scale + this.world.y };
  }

  /** Zooms to `scale`, keeping the world point under `screen` where it is. */
  private zoomAt(scale: number, screen: { x: number; y: number }): void {
    const clamped = Math.min(MAX_SCALE, Math.max(this.minScale, scale));
    const anchor = this.screenToWorld(screen);
    this.world.scale.set(clamped);
    this.world.position.set(screen.x - anchor.x * clamped, screen.y - anchor.y * clamped);
  }

  private down(event: PointerEvent): void {
    this.stop();
    this.onInteract();
    this.onHover(null);
    this.element.setPointerCapture?.(event.pointerId);
    this.pointers.set(event.pointerId, this.local(event));
    if (this.pointers.size === 1) {
      this.pressStart = this.local(event);
      this.dragged = false;
    } else if (this.pointers.size === 2) {
      const [a, b] = [...this.pointers.values()] as [{ x: number; y: number }, { x: number; y: number }];
      this.pinch = { distance: Math.hypot(a.x - b.x, a.y - b.y), scale: this.scale };
      this.dragged = true;
      this.fitted = false;
    }
  }

  private move(event: PointerEvent): void {
    const previous = this.pointers.get(event.pointerId);
    if (!previous) {
      if (event.pointerType === "mouse") {
        this.onHover(this.local(event));
      }
      return;
    }
    const current = this.local(event);
    if (this.pointers.size >= 2 && this.pinch) {
      const before = [...this.pointers.values()] as [{ x: number; y: number }, { x: number; y: number }];
      const midBefore = { x: (before[0].x + before[1].x) / 2, y: (before[0].y + before[1].y) / 2 };
      this.pointers.set(event.pointerId, current);
      const [a, b] = [...this.pointers.values()] as [{ x: number; y: number }, { x: number; y: number }];
      const midAfter = { x: (a.x + b.x) / 2, y: (a.y + b.y) / 2 };
      this.fitted = false;
      this.world.x += midAfter.x - midBefore.x;
      this.world.y += midAfter.y - midBefore.y;
      const distance = Math.hypot(a.x - b.x, a.y - b.y);
      if (this.pinch.distance > 0) {
        this.zoomAt((this.pinch.scale * distance) / this.pinch.distance, midAfter);
      }
      return;
    }
    this.pointers.set(event.pointerId, current);
    this.world.x += current.x - previous.x;
    this.world.y += current.y - previous.y;
    if (this.pressStart && Math.hypot(current.x - this.pressStart.x, current.y - this.pressStart.y) > TAP_SLOP) {
      this.dragged = true;
    }
  }

  private up(event: PointerEvent, completed: boolean): void {
    if (!this.pointers.has(event.pointerId)) {
      return;
    }
    const wasOnly = this.pointers.size === 1;
    this.pointers.delete(event.pointerId);
    if (this.pointers.size < 2) {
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
    const lines = event.deltaMode === 1 ? 16 : 1;
    this.zoomAt(this.scale * Math.exp(-event.deltaY * lines * 0.0015), this.local(event));
  }

  /**
   * Shows the whole `box` (world pixels) centred in a view of `viewWidth` × `viewHeight`, at `scale` when given (else the scale
   * that fits it); at once, or gliding there from where the view is when `glide` is set.
   */
  fit(box: Box, viewWidth: number, viewHeight: number, padding = 12, scale?: number, glide = false): void {
    const fitting = Math.min((viewWidth - 2 * padding) / box.width, (viewHeight - 2 * padding) / box.height);
    const to = {
      x: box.x + box.width / 2,
      y: box.y + box.height / 2,
      scale: Math.max(this.minScale, Math.min(scale ?? fitting, MAX_SCALE)),
    };
    this.fitted = true;
    if (!glide) {
      this.gliding = null;
      this.show(to, viewWidth, viewHeight);
      return;
    }
    const from = { ...this.screenToWorld({ x: viewWidth / 2, y: viewHeight / 2 }), scale: this.scale };
    this.gliding = { from, to, viewWidth, viewHeight, elapsed: 0 };
  }

  private show({ x, y, scale }: Sight, viewWidth: number, viewHeight: number): void {
    this.world.scale.set(scale);
    this.world.position.set(viewWidth / 2 - x * scale, viewHeight / 2 - y * scale);
  }

  /** Moves a glide on by `deltaMs`: eased, the zoom by equal ratios. */
  advance(deltaMs: number): void {
    if (!this.gliding) {
      return;
    }
    const { from, to, viewWidth, viewHeight } = this.gliding;
    this.gliding.elapsed += deltaMs;
    const share = Math.min(1, this.gliding.elapsed / GLIDE_MS);
    const eased = share < 0.5 ? 4 * share * share * share : 1 - Math.pow(-2 * share + 2, 3) / 2;
    this.show(
      {
        x: from.x + (to.x - from.x) * eased,
        y: from.y + (to.y - from.y) * eased,
        scale: from.scale * Math.pow(to.scale / from.scale, eased),
      },
      viewWidth,
      viewHeight,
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
  lookAt(centre: { x: number; y: number }, scale: number, viewWidth: number, viewHeight: number): void {
    this.stop();
    this.fitted = false;
    this.world.scale.set(Math.min(MAX_SCALE, Math.max(this.minScale, scale)));
    this.world.position.set(viewWidth / 2 - centre.x * this.scale, viewHeight / 2 - centre.y * this.scale);
  }

  /** Keeps the centre of the view on the same world point when the view changes size. */
  resized(oldWidth: number, oldHeight: number, width: number, height: number): void {
    this.world.x += (width - oldWidth) / 2;
    this.world.y += (height - oldHeight) / 2;
  }

  /** Pans (without zooming) so that `box` is in view, when it is not already. */
  reveal(box: Box, viewWidth: number, viewHeight: number, margin = 24): void {
    this.stop();
    const topLeft = this.worldToScreen({ x: box.x, y: box.y });
    const bottomRight = this.worldToScreen({ x: box.x + box.width, y: box.y + box.height });
    const inView =
      topLeft.x >= margin && topLeft.y >= margin && bottomRight.x <= viewWidth - margin && bottomRight.y <= viewHeight - margin;
    if (inView) {
      return;
    }
    this.fitted = false;
    this.world.x += viewWidth / 2 - (topLeft.x + bottomRight.x) / 2;
    this.world.y += viewHeight / 2 - (topLeft.y + bottomRight.y) / 2;
  }

  destroy(): void {
    for (const [type, handler] of this.listeners) {
      this.element.removeEventListener(type, handler as EventListener);
    }
    this.listeners.length = 0;
  }
}
