// A FloorScene built without a browser or a graphics card: stand-ins take the place of Pixi's application start, of the canvas Pixi measures
// texts with, and of what the scene asks the browser. The display objects are the real ones; nothing is painted.
import { Application, type Container, DOMAdapter, Texture, TextureSource } from "pixi.js";
import { vi } from "vitest";
import type { FloorHit } from "../../layout/hitTest";
import type { Size } from "../../layout/geometry";
import { FloorScene } from "../FloorScene";
import { writtenGraphics } from "./writtenDrawing";

/** Every letter is this wide, as a share of the font size: made up, but the same on every computer. */
const LETTER_WIDTH_SHARE = 0.6;
const ASCENT_SHARE = 0.8;
const DESCENT_SHARE = 0.2;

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

class StandInContext2D {
  font = "";

  measureText(text: string) {
    const fontSize = Number(/([\d.]+)px/.exec(this.font)?.[1]);
    const width = text.length * fontSize * LETTER_WIDTH_SHARE;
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
  const standInContext = new StandInContext2D();
  DOMAdapter.set({
    ...DOMAdapter.get(),
    createCanvas: () => ({ width: 0, height: 0, getContext: () => standInContext }) as never,
    getCanvasRenderingContext2D: () => StandInContext2D as never,
  });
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

  const motionQuery = Object.assign(new EventTarget(), { matches: reducedMotion });
  vi.stubGlobal("window", { devicePixelRatio: 1, matchMedia: () => motionQuery });
  let onResize = () => {};
  vi.stubGlobal(
    "ResizeObserver",
    class {
      constructor(onObservedResize: () => void) {
        onResize = onObservedResize;
      }
      observe() {}
      disconnect() {}
    },
  );

  const writtenTextures: string[] = [];
  const generateTexture = ({ target, frame, resolution }: { target: Parameters<typeof writtenGraphics>[0]; frame: { x: number; y: number; width: number; height: number }; resolution: number }) => {
    const label = `painted ${writtenTextures.length}`;
    writtenTextures.push([`${label} frame ${frame.x} ${frame.y} ${frame.width} ${frame.height} resolution ${resolution}`, ...writtenGraphics(target)].join("\n"));
    return new Texture({ label, source: new TextureSource({ width: frame.width, height: frame.height, resolution: 1 }) });
  };
  const canvas = Object.assign(new EventTarget(), {
    style: {},
    getBoundingClientRect: () => ({ left: 0, top: 0 }),
    setPointerCapture: () => {},
  });
  let onTick: (ticker: { deltaMS: number }) => void = () => {};
  let stage: Container | null = null;
  const applicationStart = vi.spyOn(Application.prototype, "init").mockImplementation(async function (this: Application) {
    stage = this.stage;
    Object.assign(this, {
      renderer: { canvas, generateTexture, resize: () => {} },
      ticker: { add: (listener: typeof onTick) => (onTick = listener) },
    });
  });

  const reportedHits: (FloorHit | null)[] = [];
  const host = { clientWidth: viewSize.width, clientHeight: viewSize.height, appendChild: () => {} };
  const floorScene = await FloorScene.create({
    host: host as unknown as HTMLElement,
    onSelect: (floorHit) => reportedHits.push(floorHit),
    coveredTopHeight: () => coveredTopHeight,
  });
  applicationStart.mockRestore();

  return {
    floorScene,
    stage: stage!,
    writtenTextures,
    reportedHits,
    tick: (deltaMs) => onTick({ deltaMS: deltaMs }),
    setReducedMotion(nextReducedMotion) {
      motionQuery.matches = nextReducedMotion;
      motionQuery.dispatchEvent(new Event("change"));
    },
    resize({ width, height }) {
      host.clientWidth = width;
      host.clientHeight = height;
      onResize();
    },
    dispatch: (eventType, eventFields) => void canvas.dispatchEvent(Object.assign(new Event(eventType, { cancelable: true }), eventFields)),
  };
}
