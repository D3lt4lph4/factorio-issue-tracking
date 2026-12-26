// A FloorScene built without a browser or a graphics card: stand-ins take the place of Pixi's application start, of the canvas Pixi measures
// texts with, and of what the scene asks the browser. The display objects are the real ones; nothing is painted.
import { type ApplicationOptions, type Container, Application, DOMAdapter, Texture, TextureSource } from "pixi.js";
import { type Mock, vi } from "vitest";
import type { FloorHit } from "../../layout/hitTest";
import type { Size } from "../../layout/geometry";
import { FloorScene } from "../FloorScene";
import { writtenGraphics } from "./writtenDrawing";

/** Every letter is this wide, as a share of the font size: made up, but the same on every computer. */
const LETTER_WIDTH_SHARE: number = 0.6;
const ASCENT_SHARE: number = 0.8;
const DESCENT_SHARE: number = 0.2;

export interface SceneWithoutRenderer {
  floorScene: FloorScene;
  stage: Container;
  /** The textures the scene had painted, in order: their label, size and what is on them. */
  writtenTextures: string[];
  /** What the scene reported as selected, in order. */
  reportedHits: (FloorHit | null)[];
  /** Runs one frame that lasts `deltaMs`. */
  tick(deltaMs: number): void;
  setReducedMotion(reducedMotion: boolean): void;
  resize(viewSize: Size): void;
  /** A pointer or wheel event on the canvas. */
  dispatch(eventType: string, eventFields: Record<string, unknown>): void;
}

type StandInTextMetrics = Pick<
  TextMetrics,
  "width" | "actualBoundingBoxLeft" | "actualBoundingBoxRight" | "actualBoundingBoxAscent" | "actualBoundingBoxDescent"
>;

class StandInContext2D {
  font: string = "";

  measureText(text: string): StandInTextMetrics {
    const fontSize: number = Number(/([\d.]+)px/.exec(this.font)?.[1]);
    const width: number = text.length * fontSize * LETTER_WIDTH_SHARE;
    return {
      width,
      actualBoundingBoxLeft: 0,
      actualBoundingBoxRight: width,
      actualBoundingBoxAscent: fontSize * ASCENT_SHARE,
      actualBoundingBoxDescent: fontSize * DESCENT_SHARE,
    };
  }
}

function measureTextsWithoutCanvas(): void {
  const standInContext: StandInContext2D = new StandInContext2D();
  DOMAdapter.set({
    ...DOMAdapter.get(),
    createCanvas: (): never => ({ width: 0, height: 0, getContext: (): StandInContext2D => standInContext }) as never,
    getCanvasRenderingContext2D: (): never => StandInContext2D as never,
  });
}

interface StandInMotionQuery extends EventTarget {
  matches: boolean;
}

interface StandInCanvas extends EventTarget {
  style: object;
  getBoundingClientRect: () => Pick<DOMRect, "left" | "top">;
  setPointerCapture: () => void;
}

/** The element of the page the canvas is put into. */
interface StandInHost {
  clientWidth: number;
  clientHeight: number;
  appendChild: () => void;
}

interface SceneSurroundings {
  viewSize: Size;
  /** What the user asked of the browser: true keeps the floor still. */
  reducedMotion: boolean;
  /** Of the buttons over the top of the view; without any when left out. */
  coveredTopHeight?: number;
}

export async function sceneWithoutRenderer({ viewSize, reducedMotion, coveredTopHeight = 0 }: SceneSurroundings): Promise<SceneWithoutRenderer> {
  measureTextsWithoutCanvas();

  const motionQuery: StandInMotionQuery = Object.assign(new EventTarget(), { matches: reducedMotion });
  vi.stubGlobal("window", { devicePixelRatio: 1, matchMedia: (): StandInMotionQuery => motionQuery });
  let onResize = (): void => {};
  vi.stubGlobal(
    "ResizeObserver",
    class {
      constructor(onObservedResize: () => void) {
        onResize = onObservedResize;
      }
      observe(): void {}
      disconnect(): void {}
    },
  );

  const writtenTextures: string[] = [];
  const generateTexture = ({ target, frame, resolution }: { target: Parameters<typeof writtenGraphics>[0]; frame: { x: number; y: number; width: number; height: number }; resolution: number }): Texture => {
    const label: string = `painted ${writtenTextures.length}`;
    writtenTextures.push([`${label} frame ${frame.x} ${frame.y} ${frame.width} ${frame.height} resolution ${resolution}`, ...writtenGraphics(target)].join("\n"));
    return new Texture({ label, source: new TextureSource({ width: frame.width, height: frame.height, resolution: 1 }) });
  };
  const canvas: StandInCanvas = Object.assign(new EventTarget(), {
    style: {},
    getBoundingClientRect: (): Pick<DOMRect, "left" | "top"> => ({ left: 0, top: 0 }),
    setPointerCapture: (): void => {},
  });
  let onTick: (ticker: { deltaMS: number }) => void = (): void => {};
  let stage: Container | null = null;
  const applicationStart: Mock<(options?: Partial<ApplicationOptions>) => Promise<void>> = vi.spyOn(Application.prototype, "init").mockImplementation(async function (this: Application): Promise<void> {
    stage = this.stage;
    Object.assign(this, {
      renderer: { canvas, generateTexture, resize: (): void => {} },
      ticker: { add: (listener: typeof onTick): typeof onTick => (onTick = listener) },
    });
  });

  const reportedHits: (FloorHit | null)[] = [];
  const host: StandInHost = { clientWidth: viewSize.width, clientHeight: viewSize.height, appendChild: (): void => {} };
  const floorScene: FloorScene = await FloorScene.create({
    host: host as unknown as HTMLElement,
    onSelect: (floorHit: FloorHit | null): number => reportedHits.push(floorHit),
    coveredTopHeight: (): number => coveredTopHeight,
  });
  applicationStart.mockRestore();

  return {
    floorScene,
    stage: stage!,
    writtenTextures,
    reportedHits,
    tick: (deltaMs: number): void => onTick({ deltaMS: deltaMs }),
    setReducedMotion(nextReducedMotion: boolean): void {
      motionQuery.matches = nextReducedMotion;
      motionQuery.dispatchEvent(new Event("change"));
    },
    resize({ width, height }: Size): void {
      host.clientWidth = width;
      host.clientHeight = height;
      onResize();
    },
    dispatch: (eventType: string, eventFields: Record<string, unknown>): undefined => void canvas.dispatchEvent(Object.assign(new Event(eventType, { cancelable: true }), eventFields)),
  };
}
