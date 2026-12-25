import { describe, expect, it } from "vitest";
import { factoriesInZones, type LinesDrawnAs } from "../layout/fixtures/factoriesInZones";
import { layoutFloor } from "../layout/floorLayout";
import type { TrackLayout } from "../layout/track/trackLayout";
import { TILE } from "./floorPalette";
import { trackPath } from "./trackPath";
import { type TrainMakeup, trainMakeup, WAGON_LENGTH } from "./trainMakeup";

/** The only track of a floor of two factories, three lines in the first and two in the second. */
function trackBetween({ linesOfFirst, linesOfSecond }: { linesOfFirst: LinesDrawnAs; linesOfSecond: LinesDrawnAs }): TrackLayout {
  const { floorConfiguration, floorSnapshot } = factoriesInZones([
    { zoneName: "A1", linesDrawnAs: linesOfFirst, lineCount: 3 },
    { zoneName: "B1", linesDrawnAs: linesOfSecond, lineCount: 2 },
  ]);
  return layoutFloor(floorConfiguration, floorSnapshot).tracks[0]!;
}

function makeupOn(trackLayout: TrackLayout): TrainMakeup {
  return trainMakeup(trackLayout, trackPath(trackLayout.corners));
}

/** In tiles, the x of every open wagon that stands on the level of the platforms' track when the train is at that stop. */
function wagonXsAtStop(trackLayout: TrackLayout, stopIndex: 0 | 1, factoryKey: string): number[] {
  const roundedTrackPath = trackPath(trackLayout.corners);
  const { trainCars, stopDistances } = makeupOn(trackLayout);
  const { at } = trackLayout.stops.find((stop) => stop.factoryKey === factoryKey)!;
  return trainCars
    .filter(({ kind }) => kind === "wagon")
    .map(({ distanceAhead }) => roundedTrackPath.at(stopDistances[stopIndex] + distanceAhead))
    .filter(({ y }) => Math.abs(y / TILE - at.y) < 0.01)
    .map(({ x }) => x / TILE);
}

function expectWagonAtEveryPlatform(trackLayout: TrackLayout, stopIndex: 0 | 1, factoryKey: string): void {
  const wagonXs = wagonXsAtStop(trackLayout, stopIndex, factoryKey);
  const { wagonStops } = trackLayout.stops.find((stop) => stop.factoryKey === factoryKey)!;
  for (const { centreX } of wagonStops) {
    expect(wagonXs.some((wagonX) => Math.abs(wagonX - centreX) < 0.01), `a wagon at ${centreX} among ${wagonXs.join(", ")}`).toBe(true);
  }
}

describe("trainMakeup", () => {
  it("gives a train serving platforms in one factory one wagon at each of them, whichever factory comes first", () => {
    expectWagonAtEveryPlatform(trackBetween({ linesOfFirst: "columnsDown", linesOfSecond: "rows" }), 0, "A1");
    expectWagonAtEveryPlatform(trackBetween({ linesOfFirst: "rows", linesOfSecond: "columnsUp" }), 0, "B1");
  });

  it("starts at the platforms, before the yard", () => {
    expect(makeupOn(trackBetween({ linesOfFirst: "rows", linesOfSecond: "columnsDown" })).servesPlatforms).toEqual([true, false]);
  });

  it.each<[LinesDrawnAs, LinesDrawnAs]>([
    ["columnsDown", "columnsDown"],
    ["columnsUp", "columnsDown"],
  ])("gives a train between %s and %s a wagon at every platform of both factories", (linesOfFirst, linesOfSecond) => {
    const trackLayout = trackBetween({ linesOfFirst, linesOfSecond });
    expectWagonAtEveryPlatform(trackLayout, 0, "A1");
    expectWagonAtEveryPlatform(trackLayout, 1, "B1");
  });

  it("pulls four empty wagons between two yards", () => {
    const { trainCars, servesPlatforms } = makeupOn(trackBetween({ linesOfFirst: "rows", linesOfSecond: "rows" }));
    expect(trainCars.map((trainCar) => (trainCar.kind === "wagon" ? trainCar.crateRowCount : trainCar.kind))).toEqual([0, 0, 0, 0, "engine"]);
    expect(servesPlatforms).toEqual([false, false]);
  });

  it("keeps the cars of a train apart, the engine in front", () => {
    const { trainCars } = makeupOn(trackBetween({ linesOfFirst: "columnsDown", linesOfSecond: "columnsUp" }));
    const distances = trainCars.map(({ distanceAhead }) => distanceAhead);
    expect(trainCars.at(-1)!.kind).toBe("engine");
    for (let position = 1; position < distances.length; position += 1) {
      expect(distances[position]! - distances[position - 1]!).toBeGreaterThan(WAGON_LENGTH / 2);
    }
  });
});
