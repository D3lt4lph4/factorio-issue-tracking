// The tracks as they lie on whole floors: the rules every floor must keep, whichever zones its factories stand in.
import { beforeAll, describe, expect, it } from "vitest";
import { factoriesInZones, type LinesDrawnAs } from "../fixtures/factoriesInZones";
import type { FloorConfigurationWithSnapshot } from "../fixtures/madeUpFloor";
import { groundOf, meetingOf } from "../fixtures/trackSides";
import { type FloorLayout, layoutFloor } from "../floorLayout";
import { overlaps } from "../geometry";
import type { TrackLayout } from "./trackLayout";
import { type TrackSide, sidesOf } from "./trackSide";

interface FloorOfTracks {
  linesByZoneName: LinesByZoneName;
  /** The pairs its tracks link, in the order of the chain. */
  linkedFactoryKeys: [string, string][];
}

type LinesByZoneName = [zoneName: string, linesDrawnAs: LinesDrawnAs][];

function floorOf(linesByZoneName: LinesByZoneName): FloorLayout {
  const { floorConfiguration, floorSnapshot }: FloorConfigurationWithSnapshot = factoriesInZones(linesByZoneName.map(([zoneName, linesDrawnAs]) => ({ zoneName, linesDrawnAs, lineCount: 2 })));
  return layoutFloor(floorConfiguration, floorSnapshot);
}

/** Two sides of tracks that may meet. */
interface SidePair {
  trackSide: TrackSide;
  otherSide: TrackSide;
}

/** What breaks the rules of the tracks on a floor, one text per fault. */
function trackFaults({ tracks, factories }: FloorLayout): string[] {
  const sidesOfTracks: TrackSide[][] = tracks.map(sidesOf);
  return tracks.flatMap(({ linkedFactoryKeys }, trackIndex) => {
    const trackName: string = linkedFactoryKeys.join("-");
    const trackSides: TrackSide[] = sidesOfTracks[trackIndex]!;
    const enteredFactoryKeys: string[] = factories.filter(({ rect }) => trackSides.some((trackSide) => overlaps(groundOf(trackSide), rect))).map(({ factoryKey }) => factoryKey);
    // The factories come in the order of their zones, the two of a track in the order of the chain.
    const entersOnlyItsFactories: boolean = enteredFactoryKeys.length === linkedFactoryKeys.length && linkedFactoryKeys.every((factoryKey) => enteredFactoryKeys.includes(factoryKey));
    const faults: string[] = entersOnlyItsFactories ? [] : [`${trackName} enters ${enteredFactoryKeys.join(", ")}`];
    const laterSides: TrackSide[] = sidesOfTracks.slice(trackIndex + 1).flat();
    // The sides next to each other of one track meet at their corner.
    const pairsOfOneTrack: SidePair[] = trackSides.flatMap((trackSide, sideIndex) =>
      trackSides.slice(sideIndex + 2, sideIndex === 0 ? -1 : undefined).map((otherSide) => ({ trackSide, otherSide })),
    );
    const pairsOfTwoTracks: SidePair[] = trackSides.flatMap((trackSide) => laterSides.map((otherSide) => ({ trackSide, otherSide })));
    const sharesGround: boolean = [...pairsOfOneTrack, ...pairsOfTwoTracks].some(({ trackSide, otherSide }) => meetingOf(trackSide, otherSide) === "sharedGround");
    return sharesGround ? [...faults, `${trackName} shares ground with a track`] : faults;
  });
}

/** How often two tracks cross, or one track crosses itself. */
function crossingCountOf(trackLayout: TrackLayout, otherTrackLayout: TrackLayout): number {
  const pairsOfSides: SidePair[] = sidesOf(trackLayout).flatMap((trackSide, sideIndex) =>
    sidesOf(otherTrackLayout)
      .slice(trackLayout === otherTrackLayout ? sideIndex + 1 : 0)
      .map((otherSide) => ({ trackSide, otherSide })),
  );
  return pairsOfSides.filter(({ trackSide, otherSide }) => meetingOf(trackSide, otherSide) === "crossing").length;
}

function tracksCrossingThemselves({ tracks }: FloorLayout): string[] {
  return tracks.filter((trackLayout) => crossingCountOf(trackLayout, trackLayout) > 0).map(({ linkedFactoryKeys }) => linkedFactoryKeys.join("-"));
}

/** The pairs of tracks of one factory that cross each other: in the chain, each track and the next. */
function crossingTracksOfOneFactory({ tracks }: FloorLayout): string[] {
  return tracks.slice(1).flatMap((nextTrackLayout, trackIndex) => {
    const trackLayout: TrackLayout = tracks[trackIndex]!;
    const cross: boolean = crossingCountOf(trackLayout, nextTrackLayout) > 0;
    return cross ? [`${trackLayout.linkedFactoryKeys.join("-")} crosses ${nextTrackLayout.linkedFactoryKeys.join("-")}`] : [];
  });
}

function hasCrossing({ tracks }: FloorLayout): boolean {
  return tracks.some((trackLayout, trackIndex) => tracks.slice(trackIndex).some((otherTrackLayout) => crossingCountOf(trackLayout, otherTrackLayout) > 0));
}

const FLOORS: Record<string, FloorOfTracks> = {
  "two factories side by side": {
    linesByZoneName: [
      ["A1", "rows"],
      ["B1", "columnsDown"],
    ],
    linkedFactoryKeys: [["A1", "B1"]],
  },
  "two factories one above the other": {
    linesByZoneName: [
      ["A1", "rows"],
      ["A2", "rows"],
    ],
    linkedFactoryKeys: [["A1", "A2"]],
  },
  "a factory alone in a far zone": {
    linesByZoneName: [
      ["A1", "rows"],
      ["C2", "columnsUp"],
    ],
    linkedFactoryKeys: [["A1", "C2"]],
  },
  "three factories in a line": {
    linesByZoneName: [
      ["A1", "columnsDown"],
      ["B1", "rows"],
      ["C1", "columnsUp"],
    ],
    linkedFactoryKeys: [
      ["A1", "B1"],
      ["B1", "C1"],
    ],
  },
  "three factories in an L": {
    linesByZoneName: [
      ["A1", "rows"],
      ["B1", "columnsUp"],
      ["B2", "columnsDown"],
    ],
    linkedFactoryKeys: [
      ["A1", "B1"],
      ["B1", "B2"],
    ],
  },
  "four factories in a square": {
    linesByZoneName: [
      ["A1", "rows"],
      ["B1", "columnsDown"],
      ["A2", "columnsUp"],
      ["B2", "columnsDown"],
    ],
    linkedFactoryKeys: [
      ["A1", "B1"],
      ["B1", "B2"],
      ["B2", "A2"],
    ],
  },
};

describe.each(Object.entries(FLOORS))("the tracks of %s", (_floorName, { linesByZoneName, linkedFactoryKeys }) => {
  const floorLayout: FloorLayout = floorOf(linesByZoneName);

  it("link the factories into one chain", () => {
    expect(floorLayout.tracks.map((track) => track.linkedFactoryKeys)).toEqual(linkedFactoryKeys);
  });

  it("run through the two factories they link and no other, share no rail, and cross only at right angles", () => {
    expect(trackFaults(floorLayout)).toEqual([]);
  });

  it("are the same however the configuration orders the factories", () => {
    expect(floorOf([...linesByZoneName].reverse()).tracks).toEqual(floorLayout.tracks);
  });
});

/** Laying hundreds of floors takes some seconds. */
const MANY_FLOORS_TIMEOUT_MS: number = 60_000;

/** Every way to choose `zoneCount` of the zones. */
function choicesOf(zoneNames: string[], zoneCount: number): string[][] {
  if (zoneCount === 0) {
    return [[]];
  }
  return zoneNames.flatMap((zoneName, zoneIndex) => choicesOf(zoneNames.slice(zoneIndex + 1), zoneCount - 1).map((otherZoneNames) => [zoneName, ...otherZoneNames]));
}

describe.each([
  { factoryCount: 2, floorCountWithCrossing: 0 },
  { factoryCount: 3, floorCountWithCrossing: 0 },
  { factoryCount: 4, floorCountWithCrossing: 0 },
  { factoryCount: 5, floorCountWithCrossing: 6 },
])("the tracks between any $factoryCount zones of a grid of three by three", ({ factoryCount, floorCountWithCrossing }) => {
  const zoneNames: string[] = ["A1", "B1", "C1", "A2", "B2", "C2", "A3", "B3", "C3"];
  const linesInTurn: LinesDrawnAs[] = ["rows", "columnsDown", "columnsUp"];
  const floorLayoutsByName: Map<string, FloorLayout> = new Map();

  beforeAll(() => {
    for (const chosenZoneNames of choicesOf(zoneNames, factoryCount)) {
      linesInTurn.forEach((firstLinesDrawnAs, firstLinesPosition) => {
        const linesByZoneName: LinesByZoneName = chosenZoneNames.map((zoneName, position): LinesByZoneName[number] => [zoneName, linesInTurn[(position + firstLinesPosition) % linesInTurn.length]!]);
        floorLayoutsByName.set(`${chosenZoneNames.join(" ")} from ${firstLinesDrawnAs}`, floorOf(linesByZoneName));
      });
    }
  }, MANY_FLOORS_TIMEOUT_MS);

  /** What `faultsOf` finds on each floor, under the name of the floor; floors without any are left out. */
  function faultsByFloor(faultsOf: (floorLayout: FloorLayout) => string[]): string[] {
    return [...floorLayoutsByName].flatMap(([floorName, floorLayout]) => faultsOf(floorLayout).map((fault) => `${floorName}: ${fault}`));
  }

  it("run through the two factories they link and no other, share no rail, and cross only at right angles", () => {
    expect(faultsByFloor(trackFaults)).toEqual([]);
  });

  it("never cross themselves", () => {
    expect(faultsByFloor(tracksCrossingThemselves)).toEqual([]);
  });

  it("never cross the other track of a factory", () => {
    expect(faultsByFloor(crossingTracksOfOneFactory)).toEqual([]);
  });

  it(`cross on ${floorCountWithCrossing} of the floors at most`, () => {
    expect([...floorLayoutsByName.values()].filter(hasCrossing).length).toBeLessThanOrEqual(floorCountWithCrossing);
  });
});

describe("the two tracks of one factory", () => {
  it.each<{ floorName: string; linesByZoneName: LinesByZoneName }>([
    {
      floorName: "an L around a factory of columns flowing down",
      linesByZoneName: [
        ["A1", "rows"],
        ["B1", "columnsDown"],
        ["B2", "columnsUp"],
      ],
    },
    {
      floorName: "an L around a factory of columns flowing up",
      linesByZoneName: [
        ["A1", "columnsDown"],
        ["B1", "columnsUp"],
        ["B2", "rows"],
      ],
    },
    {
      floorName: "an L around a factory of rows",
      linesByZoneName: [
        ["A1", "columnsUp"],
        ["B1", "rows"],
        ["B2", "columnsDown"],
      ],
    },
    { floorName: "a square", linesByZoneName: FLOORS["four factories in a square"]!.linesByZoneName },
    {
      floorName: "a square starting with columns",
      linesByZoneName: [
        ["A1", "columnsUp"],
        ["B1", "rows"],
        ["A2", "columnsDown"],
        ["B2", "columnsUp"],
      ],
    },
    {
      floorName: "a square with rows at its two ends",
      linesByZoneName: [
        ["A1", "rows"],
        ["B1", "columnsDown"],
        ["A2", "columnsUp"],
        ["B2", "rows"],
      ],
    },
    {
      floorName: "a floor where one of them has to lead round a factory",
      linesByZoneName: [
        ["A1", "columnsUp"],
        ["C1", "rows"],
        ["B2", "columnsDown"],
      ],
    },
  ])("do not cross each other on $floorName", ({ linesByZoneName }) => {
    expect(crossingTracksOfOneFactory(floorOf(linesByZoneName))).toEqual([]);
  });

  it("do not cross each other where the first search for their routes finds no way", () => {
    const { floorConfiguration, floorSnapshot }: FloorConfigurationWithSnapshot = factoriesInZones([
      { zoneName: "C1", linesDrawnAs: "columnsUp", lineCount: 1 },
      { zoneName: "A3", linesDrawnAs: "rows", lineCount: 4 },
      { zoneName: "B3", linesDrawnAs: "columnsUp", lineCount: 1 },
      { zoneName: "D3", linesDrawnAs: "columnsDown", lineCount: 4 },
      { zoneName: "C4", linesDrawnAs: "columnsUp", lineCount: 5 },
    ]);
    expect(crossingTracksOfOneFactory(layoutFloor(floorConfiguration, floorSnapshot))).toEqual([]);
  });

  it("swap places inside it when they would cross in the order of the zones they lead to", () => {
    const floorLayout: FloorLayout = floorOf([
      ["B1", "columnsUp"],
      ["C1", "rows"],
      ["A2", "columnsDown"],
    ]);
    const [stopXFromLeftZone, stopXFromRightZone]: number[] = ["A2", "B1"].map((otherFactoryKey) => {
      const trackLayout: TrackLayout = floorLayout.tracks.find(({ linkedFactoryKeys }) => linkedFactoryKeys.includes("C1") && linkedFactoryKeys.includes(otherFactoryKey))!;
      return trackLayout.stops.find(({ factoryKey }) => factoryKey === "C1")!.at.x;
    });
    expect(stopXFromLeftZone).toBeGreaterThan(stopXFromRightZone!);
    expect(crossingTracksOfOneFactory(floorLayout)).toEqual([]);
  });
});

it("lays no track on a floor of one factory", () => {
  expect(floorOf([["B3", "columnsDown"]]).tracks).toEqual([]);
});
