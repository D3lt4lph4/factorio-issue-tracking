import { describe, expect, it } from "vitest";
import type { Factory } from "../../api/generated/Factory";
import type { FloorSnapshot } from "../../api/generated/FloorSnapshot";
import sampleFactory from "./fixtures/sampleFactory.json";
import sampleFloor from "./fixtures/sampleFloor.json";
import { layoutFloor } from "./floorLayout";
import { contains } from "./geometry";
import { factoryFrame, initialFrame } from "./initialFrame";

const layout = layoutFloor(sampleFactory as Factory, sampleFloor as FloorSnapshot);

describe("factoryFrame", () => {
  it("holds the whole factory, and is null for a factory the floor does not have", () => {
    const main = layout.factories.find((factory) => factory.kind === "main")!;
    const frame = factoryFrame(layout, "main")!;
    expect(contains(frame, { x: main.rect.x, y: main.rect.y })).toBe(true);
    expect(contains(frame, { x: main.rect.x + main.rect.w, y: main.rect.y + main.rect.h })).toBe(true);
    // The sample floor has no line shipping by train.
    expect(factoryFrame(layout, "up")).toBeNull();
  });
});

describe("initialFrame", () => {
  it("shows the whole floor on a wide view", () => {
    expect(initialFrame(layout, 1440, 780)).toEqual({ x: 0, y: 0, w: layout.width, h: layout.height });
  });

  it("fits a phone to the floor's height, around the first bottleneck", () => {
    const frame = initialFrame(layout, 390, 520);
    expect(frame.h).toBe(layout.height);
    expect(frame.y).toBe(0);
    expect(frame.w / frame.h).toBeCloseTo(390 / 520);
    const review = layout.stations.find((station) => station.station.state === "bottleneck")!;
    expect(frame.x).toBeLessThan(review.rect.x);
    expect(frame.x + frame.w).toBeGreaterThan(review.rect.x + review.rect.w);
    expect(frame.x + frame.w).toBeLessThanOrEqual(layout.width);
  });

  it("falls back to the first blocked station, else the middle of the floor", () => {
    const blocked = structuredClone(layout);
    for (const station of blocked.stations) {
      if (station.station.state === "bottleneck") {
        station.station = { ...station.station, state: "running" };
      }
    }
    const doing = blocked.stations.find((station) => station.station.state === "blocked")!;
    const frame = initialFrame(blocked, 390, 520);
    expect(frame.x + frame.w / 2).toBeCloseTo(Math.min(blocked.width - frame.w / 2, doing.rect.x + doing.rect.w / 2));
  });
});
