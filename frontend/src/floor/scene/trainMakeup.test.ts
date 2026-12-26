import { describe, expect, it } from "vitest";
import { factoriesInZones } from "../layout/fixtures/factoriesInZones";
import { LinesDrawnAs } from "../layout/fixtures/LinesDrawnAs";
import type { FloorConfigurationWithSnapshot } from "../layout/fixtures/madeUpFloor";
import { RecordedFloorName } from "../layout/fixtures/RecordedFloorName";
import { recordedFloors } from "../layout/fixtures/recordedFloors";
import { layoutFloor } from "../layout/floorLayout";
import type { TrackLayout, TrackStop } from "../layout/track/trackLayout";
import { TILE } from "./floorPalette";
import { type TrackPath, trackPath } from "./trackPath";
import { TrainCarKind } from "./TrainCarKind";
import { type TrainMakeup, trainMakeup, WAGON_LENGTH } from "./trainMakeup";

/** The makeup of the train on each track of the recorded floor of rocket columns: from the yard to them, then from them to a factory with one platform. */
function makeupsPastRocketColumns(): TrainMakeup[] {
  const { floorConfiguration, floorSnapshot }: FloorConfigurationWithSnapshot = recordedFloors[RecordedFloorName.RocketColumnsLinked];
  return layoutFloor(floorConfiguration, floorSnapshot).tracks.map(makeupOn);
}

/** The only track of a floor of two factories, three lines in the first and two in the second. */
function trackBetween({ linesOfFirst, linesOfSecond }: { linesOfFirst: LinesDrawnAs; linesOfSecond: LinesDrawnAs }): TrackLayout {
  const { floorConfiguration, floorSnapshot }: FloorConfigurationWithSnapshot = factoriesInZones([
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
  const roundedTrackPath: TrackPath = trackPath(trackLayout.corners);
  const { trainCars, stopDistances }: TrainMakeup = makeupOn(trackLayout);
  const { at }: TrackStop = trackLayout.stops.find((stop) => stop.factoryKey === factoryKey)!;
  return trainCars
    .filter(({ kind }) => kind === TrainCarKind.Wagon)
    .map(({ distanceAhead }) => roundedTrackPath.at(stopDistances[stopIndex] + distanceAhead))
    .filter(({ y }) => Math.abs(y / TILE - at.y) < 0.01)
    .map(({ x }) => x / TILE);
}

function expectWagonAtEveryPlatform(trackLayout: TrackLayout, stopIndex: 0 | 1, factoryKey: string): void {
  const wagonXs: number[] = wagonXsAtStop(trackLayout, stopIndex, factoryKey);
  const { wagonStops }: TrackStop = trackLayout.stops.find((stop) => stop.factoryKey === factoryKey)!;
  for (const { centreX } of wagonStops) {
    expect(wagonXs.some((wagonX) => Math.abs(wagonX - centreX) < 0.01), `a wagon at ${centreX} among ${wagonXs.join(", ")}`).toBe(true);
  }
}

describe("trainMakeup", () => {
  it("gives a train serving platforms in one factory one wagon at each of them, whichever factory comes first", () => {
    expectWagonAtEveryPlatform(trackBetween({ linesOfFirst: LinesDrawnAs.ColumnsDown, linesOfSecond: LinesDrawnAs.Rows }), 0, "A1");
    expectWagonAtEveryPlatform(trackBetween({ linesOfFirst: LinesDrawnAs.Rows, linesOfSecond: LinesDrawnAs.ColumnsUp }), 0, "B1");
  });

  it("starts at the platforms, before the yard", () => {
    expect(makeupOn(trackBetween({ linesOfFirst: LinesDrawnAs.Rows, linesOfSecond: LinesDrawnAs.ColumnsDown })).servesPlatforms).toEqual([true, false]);
  });

  it.each<[LinesDrawnAs, LinesDrawnAs]>([
    [LinesDrawnAs.ColumnsDown, LinesDrawnAs.ColumnsDown],
    [LinesDrawnAs.ColumnsUp, LinesDrawnAs.ColumnsDown],
  ])("gives a train between %s and %s a wagon at every platform of both factories", (linesOfFirst, linesOfSecond) => {
    const trackLayout: TrackLayout = trackBetween({ linesOfFirst, linesOfSecond });
    expectWagonAtEveryPlatform(trackLayout, 0, "A1");
    expectWagonAtEveryPlatform(trackLayout, 1, "B1");
  });

  it("pulls four empty wagons between two yards", () => {
    const { trainCars, servesPlatforms }: TrainMakeup = makeupOn(trackBetween({ linesOfFirst: LinesDrawnAs.Rows, linesOfSecond: LinesDrawnAs.Rows }));
    expect(trainCars.map((trainCar) => (trainCar.kind === TrainCarKind.Wagon ? trainCar.crateRowCount : trainCar.kind))).toEqual([0, 0, 0, 0, TrainCarKind.Engine]);
    expect(servesPlatforms).toEqual([false, false]);
  });

  it("pulls four empty wagons between a yard and columns that all ship by rocket", () => {
    const { trainCars, servesPlatforms }: TrainMakeup = makeupsPastRocketColumns()[0]!;
    expect(trainCars.map((trainCar) => (trainCar.kind === TrainCarKind.Wagon ? trainCar.crateRowCount : trainCar.kind))).toEqual([0, 0, 0, 0, TrainCarKind.Engine]);
    expect(servesPlatforms).toEqual([false, false]);
  });

  it("serves only the platform of the other factory when the columns of one all ship by rocket", () => {
    const { trainCars, servesPlatforms }: TrainMakeup = makeupsPastRocketColumns()[1]!;
    expect(trainCars.map(({ kind }) => kind)).toEqual([TrainCarKind.Wagon, TrainCarKind.Engine]);
    expect(servesPlatforms).toEqual([true, false]);
  });

  it("gives the train between factories of rocket and train columns one wagon per platform", () => {
    const { floorConfiguration, floorSnapshot }: FloorConfigurationWithSnapshot = recordedFloors[RecordedFloorName.RocketAndTrainColumns];
    const trackLayout: TrackLayout = layoutFloor(floorConfiguration, floorSnapshot).tracks[0]!;
    expect(makeupOn(trackLayout).trainCars.filter(({ kind }) => kind === TrainCarKind.Wagon)).toHaveLength(4);
    expectWagonAtEveryPlatform(trackLayout, 0, trackLayout.linkedFactoryKeys[0]);
    expectWagonAtEveryPlatform(trackLayout, 1, trackLayout.linkedFactoryKeys[1]);
  });

  it("keeps the cars of a train apart, the engine in front", () => {
    const { trainCars }: TrainMakeup = makeupOn(trackBetween({ linesOfFirst: LinesDrawnAs.ColumnsDown, linesOfSecond: LinesDrawnAs.ColumnsUp }));
    const distances: number[] = trainCars.map(({ distanceAhead }) => distanceAhead);
    expect(trainCars.at(-1)!.kind).toBe(TrainCarKind.Engine);
    for (let position: number = 1; position < distances.length; position += 1) {
      expect(distances[position]! - distances[position - 1]!).toBeGreaterThan(WAGON_LENGTH / 2);
    }
  });
});
