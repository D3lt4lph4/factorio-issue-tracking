import { describe, expect, it } from "vitest";
import { factoriesInZones } from "../layout/fixtures/factoriesInZones";
import { LinesDrawnAs } from "../layout/fixtures/LinesDrawnAs";
import type { FloorConfigurationWithSnapshot } from "../layout/fixtures/madeUpFloor";
import { RecordedFloorName } from "../layout/fixtures/RecordedFloorName";
import { recordedFloors } from "../layout/fixtures/recordedFloors";
import { layoutFloor } from "../layout/floorLayout";
import type { TrackLayout, TrackStop } from "../layout/track/trackLayout";
import { TILE } from "./floorPalette";
import { type TrackPath, trackPath, type PathPoint } from "./trackPath";
import { TrainCarKind } from "./TrainCarKind";
import { type TrainMakeup, trainMakeup, WAGON_LENGTH, type TrainCar } from "./trainMakeup";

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
  const { at }: TrackStop = trackLayout.stops.find((stop: TrackStop): boolean => stop.factoryKey === factoryKey)!;
  return trainCars
    .filter(({ kind }: TrainCar): boolean => kind === TrainCarKind.Wagon)
    .map(({ distanceAhead }: TrainCar): PathPoint => roundedTrackPath.at(stopDistances[stopIndex] + distanceAhead))
    .filter(({ y }: PathPoint): boolean => Math.abs(y / TILE - at.y) < 0.01)
    .map(({ x }: PathPoint): number => x / TILE);
}

function expectWagonAtEveryPlatform(trackLayout: TrackLayout, stopIndex: 0 | 1, factoryKey: string): void {
  const wagonXs: number[] = wagonXsAtStop(trackLayout, stopIndex, factoryKey);
  const { wagonStops }: TrackStop = trackLayout.stops.find((stop: TrackStop): boolean => stop.factoryKey === factoryKey)!;
  for (const { centreX } of wagonStops) {
    expect(wagonXs.some((wagonX: number): boolean => Math.abs(wagonX - centreX) < 0.01), `a wagon at ${centreX} among ${wagonXs.join(", ")}`).toBe(true);
  }
}

const ON_FIRST_TRACK: number = 0;
const ON_SECOND_TRACK: number = 1;
const EMPTY_WAGONS_AND_ENGINE: (number | TrainCarKind)[] = [0, 0, 0, 0, TrainCarKind.Engine];

/** The cars of a train as the crate rows of each wagon, and the engine. */
function crateRowsOf({ trainCars }: TrainMakeup): (number | TrainCarKind)[] {
  return trainCars.map((trainCar: TrainCar): number | TrainCarKind => (trainCar.kind === TrainCarKind.Wagon ? trainCar.crateRowCount : trainCar.kind));
}

describe("trainMakeup", (): void => {
  it("gives a train serving platforms in one factory one wagon at each of them, whichever factory comes first", (): void => {
    expectWagonAtEveryPlatform(trackBetween({ linesOfFirst: LinesDrawnAs.ColumnsDown, linesOfSecond: LinesDrawnAs.Rows }), 0, "A1");
    expectWagonAtEveryPlatform(trackBetween({ linesOfFirst: LinesDrawnAs.Rows, linesOfSecond: LinesDrawnAs.ColumnsUp }), 0, "B1");
  });

  it("starts at the platforms, before the yard", (): void => {
    expect(makeupOn(trackBetween({ linesOfFirst: LinesDrawnAs.Rows, linesOfSecond: LinesDrawnAs.ColumnsDown })).servesPlatforms).toEqual([true, false]);
  });

  it.each<[LinesDrawnAs, LinesDrawnAs]>([
    [LinesDrawnAs.ColumnsDown, LinesDrawnAs.ColumnsDown],
    [LinesDrawnAs.ColumnsUp, LinesDrawnAs.ColumnsDown],
  ])("gives a train between %s and %s a wagon at every platform of both factories", (linesOfFirst: LinesDrawnAs, linesOfSecond: LinesDrawnAs): void => {
    const trackLayout: TrackLayout = trackBetween({ linesOfFirst, linesOfSecond });
    expectWagonAtEveryPlatform(trackLayout, 0, "A1");
    expectWagonAtEveryPlatform(trackLayout, 1, "B1");
  });

  describe("between two yards", (): void => {
    const makeupBetweenYards = (): TrainMakeup => makeupOn(trackBetween({ linesOfFirst: LinesDrawnAs.Rows, linesOfSecond: LinesDrawnAs.Rows }));

    it("pulls four empty wagons", (): void => {
      expect(crateRowsOf(makeupBetweenYards())).toEqual(EMPTY_WAGONS_AND_ENGINE);
    });

    it("serves no platform", (): void => {
      expect(makeupBetweenYards().servesPlatforms).toEqual([false, false]);
    });
  });

  describe("between a yard and columns that all ship by rocket", (): void => {
    const makeupToRocketColumns = (): TrainMakeup => makeupsPastRocketColumns()[ON_FIRST_TRACK]!;

    it("pulls four empty wagons", (): void => {
      expect(crateRowsOf(makeupToRocketColumns())).toEqual(EMPTY_WAGONS_AND_ENGINE);
    });

    it("serves no platform", (): void => {
      expect(makeupToRocketColumns().servesPlatforms).toEqual([false, false]);
    });
  });

  describe("between columns that all ship by rocket and a factory with one platform", (): void => {
    const makeupFromRocketColumns = (): TrainMakeup => makeupsPastRocketColumns()[ON_SECOND_TRACK]!;

    it("pulls one wagon", (): void => {
      expect(makeupFromRocketColumns().trainCars.map(({ kind }: TrainCar): TrainCarKind => kind)).toEqual([TrainCarKind.Wagon, TrainCarKind.Engine]);
    });

    it("serves only the platform of the other factory", (): void => {
      expect(makeupFromRocketColumns().servesPlatforms).toEqual([true, false]);
    });
  });

  it("gives the train between factories of rocket and train columns one wagon per platform", (): void => {
    const { floorConfiguration, floorSnapshot }: FloorConfigurationWithSnapshot = recordedFloors[RecordedFloorName.RocketAndTrainColumns];
    const trackLayout: TrackLayout = layoutFloor(floorConfiguration, floorSnapshot).tracks[0]!;
    const PLATFORM_COUNT: number = 4;
    expect(makeupOn(trackLayout).trainCars.filter(({ kind }: TrainCar): boolean => kind === TrainCarKind.Wagon)).toHaveLength(PLATFORM_COUNT);
    expectWagonAtEveryPlatform(trackLayout, 0, trackLayout.linkedFactoryKeys[0]);
    expectWagonAtEveryPlatform(trackLayout, 1, trackLayout.linkedFactoryKeys[1]);
  });

  describe("the cars of a train", (): void => {
    const carsOfTrain = (): TrainMakeup["trainCars"] => makeupOn(trackBetween({ linesOfFirst: LinesDrawnAs.ColumnsDown, linesOfSecond: LinesDrawnAs.ColumnsUp })).trainCars;

    it("have the engine in front", (): void => {
      expect(carsOfTrain().at(-1)!.kind).toBe(TrainCarKind.Engine);
    });

    it("are kept apart", (): void => {
      const distances: number[] = carsOfTrain().map(({ distanceAhead }: TrainCar): number => distanceAhead);
      for (let position: number = 1; position < distances.length; position += 1) {
        expect(distances[position]! - distances[position - 1]!).toBeGreaterThan(WAGON_LENGTH / 2);
      }
    });
  });
});
