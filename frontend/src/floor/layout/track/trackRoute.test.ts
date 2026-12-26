// The tracks as they lie on whole floors: the rules every floor must keep, whichever zones its factories stand in.
import { beforeAll, describe, expect, it } from "vitest";
import { factoriesInZones } from "../fixtures/factoriesInZones";
import { LinesDrawnAs } from "../fixtures/LinesDrawnAs";
import type { FloorConfigurationWithSnapshot } from "../fixtures/madeUpFloor";
import { TrackSideMeeting } from "../fixtures/TrackSideMeeting";
import { groundOf, meetingOf } from "../fixtures/trackSides";
import { type FloorLayout, layoutFloor } from "../floorLayout";
import { overlaps } from "../geometry";
import type { TrackLayout, TrackStop } from "./trackLayout";
import { type TrackSide, sidesOf } from "./trackSide";
import type { FactoryLayout } from "../factory/factoryLayout";

interface FloorOfTracks {
  linesByZoneName: LinesByZoneName;
  /** The pairs its tracks link, in the order of the chain. */
  linkedFactoryKeys: [string, string][];
}

type LinesByZoneName = [zoneName: string, linesDrawnAs: LinesDrawnAs][];

function floorOf(linesByZoneName: LinesByZoneName): FloorLayout {
  const { floorConfiguration, floorSnapshot }: FloorConfigurationWithSnapshot = factoriesInZones(linesByZoneName.map(([zoneName, linesDrawnAs]: [zoneName: string, linesDrawnAs: LinesDrawnAs]) => ({ zoneName, linesDrawnAs, lineCount: 2 })));
  return layoutFloor(floorConfiguration, floorSnapshot);
}

/** Two sides of tracks that may meet. */
interface SidePair {
  trackSide: TrackSide;
  otherSide: TrackSide;
}

/** The tracks that do not run through exactly the two factories they link, one text per fault. */
function wrongFactoriesEntered({ tracks, factories }: FloorLayout): string[] {
  return tracks.flatMap((trackLayout: TrackLayout) => {
    const { linkedFactoryKeys }: TrackLayout = trackLayout;
    const trackName: string = linkedFactoryKeys.join("-");
    const trackSides: TrackSide[] = sidesOf(trackLayout);
    const enteredFactoryKeys: string[] = factories.filter(({ rect }: FactoryLayout) => trackSides.some((trackSide: TrackSide) => overlaps(groundOf(trackSide), rect))).map(({ factoryKey }: FactoryLayout) => factoryKey);
    // The factories come in the order of their zones, the two of a track in the order of the chain.
    const entersOnlyItsFactories: boolean = enteredFactoryKeys.length === linkedFactoryKeys.length && linkedFactoryKeys.every((factoryKey: string) => enteredFactoryKeys.includes(factoryKey));
    return entersOnlyItsFactories ? [] : [`${trackName} enters ${enteredFactoryKeys.join(", ")}`];
  });
}

/** The tracks that run along their own rails or another track's, or cross them other than at a right angle, one text per fault. */
function sharedRails({ tracks }: FloorLayout): string[] {
  const sidesOfTracks: TrackSide[][] = tracks.map(sidesOf);
  return tracks.flatMap(({ linkedFactoryKeys }: TrackLayout, trackIndex: number) => {
    const trackSides: TrackSide[] = sidesOfTracks[trackIndex]!;
    const laterSides: TrackSide[] = sidesOfTracks.slice(trackIndex + 1).flat();
    // The sides next to each other of one track meet at their corner.
    const pairsOfOneTrack: SidePair[] = trackSides.flatMap((trackSide: TrackSide, sideIndex: number) =>
      trackSides.slice(sideIndex + 2, sideIndex === 0 ? -1 : undefined).map((otherSide: TrackSide) => ({ trackSide, otherSide })),
    );
    const pairsOfTwoTracks: SidePair[] = trackSides.flatMap((trackSide: TrackSide) => laterSides.map((otherSide: TrackSide) => ({ trackSide, otherSide })));
    const sharesGround: boolean = [...pairsOfOneTrack, ...pairsOfTwoTracks].some(({ trackSide, otherSide }: SidePair) => meetingOf(trackSide, otherSide) === TrackSideMeeting.SharedGround);
    return sharesGround ? [`${linkedFactoryKeys.join("-")} shares ground with a track`] : [];
  });
}

/** How often two tracks cross, or one track crosses itself. */
function crossingCountOf(trackLayout: TrackLayout, otherTrackLayout: TrackLayout): number {
  const pairsOfSides: SidePair[] = sidesOf(trackLayout).flatMap((trackSide: TrackSide, sideIndex: number) =>
    sidesOf(otherTrackLayout)
      .slice(trackLayout === otherTrackLayout ? sideIndex + 1 : 0)
      .map((otherSide: TrackSide) => ({ trackSide, otherSide })),
  );
  return pairsOfSides.filter(({ trackSide, otherSide }: SidePair) => meetingOf(trackSide, otherSide) === TrackSideMeeting.Crossing).length;
}

function tracksCrossingThemselves({ tracks }: FloorLayout): string[] {
  return tracks.filter((trackLayout: TrackLayout) => crossingCountOf(trackLayout, trackLayout) > 0).map(({ linkedFactoryKeys }: TrackLayout) => linkedFactoryKeys.join("-"));
}

/** The pairs of tracks of one factory that cross each other: in the chain, each track and the next. */
function crossingTracksOfOneFactory({ tracks }: FloorLayout): string[] {
  return tracks.slice(1).flatMap((nextTrackLayout: TrackLayout, trackIndex: number) => {
    const trackLayout: TrackLayout = tracks[trackIndex]!;
    const cross: boolean = crossingCountOf(trackLayout, nextTrackLayout) > 0;
    return cross ? [`${trackLayout.linkedFactoryKeys.join("-")} crosses ${nextTrackLayout.linkedFactoryKeys.join("-")}`] : [];
  });
}

function hasCrossing({ tracks }: FloorLayout): boolean {
  return tracks.some((trackLayout: TrackLayout, trackIndex: number) => tracks.slice(trackIndex).some((otherTrackLayout: TrackLayout) => crossingCountOf(trackLayout, otherTrackLayout) > 0));
}

const FLOORS: Record<string, FloorOfTracks> = {
  "two factories side by side": {
    linesByZoneName: [
      ["A1", LinesDrawnAs.Rows],
      ["B1", LinesDrawnAs.ColumnsDown],
    ],
    linkedFactoryKeys: [["A1", "B1"]],
  },
  "two factories one above the other": {
    linesByZoneName: [
      ["A1", LinesDrawnAs.Rows],
      ["A2", LinesDrawnAs.Rows],
    ],
    linkedFactoryKeys: [["A1", "A2"]],
  },
  "a factory alone in a far zone": {
    linesByZoneName: [
      ["A1", LinesDrawnAs.Rows],
      ["C2", LinesDrawnAs.ColumnsUp],
    ],
    linkedFactoryKeys: [["A1", "C2"]],
  },
  "three factories in a line": {
    linesByZoneName: [
      ["A1", LinesDrawnAs.ColumnsDown],
      ["B1", LinesDrawnAs.Rows],
      ["C1", LinesDrawnAs.ColumnsUp],
    ],
    linkedFactoryKeys: [
      ["A1", "B1"],
      ["B1", "C1"],
    ],
  },
  "three factories in an L": {
    linesByZoneName: [
      ["A1", LinesDrawnAs.Rows],
      ["B1", LinesDrawnAs.ColumnsUp],
      ["B2", LinesDrawnAs.ColumnsDown],
    ],
    linkedFactoryKeys: [
      ["A1", "B1"],
      ["B1", "B2"],
    ],
  },
  "four factories in a square": {
    linesByZoneName: [
      ["A1", LinesDrawnAs.Rows],
      ["B1", LinesDrawnAs.ColumnsDown],
      ["A2", LinesDrawnAs.ColumnsUp],
      ["B2", LinesDrawnAs.ColumnsDown],
    ],
    linkedFactoryKeys: [
      ["A1", "B1"],
      ["B1", "B2"],
      ["B2", "A2"],
    ],
  },
};

describe.each(Object.entries(FLOORS))("the tracks of %s", (_floorName: string, { linesByZoneName, linkedFactoryKeys }: FloorOfTracks) => {
  const floorLayout: FloorLayout = floorOf(linesByZoneName);

  it("link the factories into one chain", () => {
    expect(floorLayout.tracks.map((track: TrackLayout) => track.linkedFactoryKeys)).toEqual(linkedFactoryKeys);
  });

  it("run through the two factories they link and no other", () => {
    expect(wrongFactoriesEntered(floorLayout)).toEqual([]);
  });

  it("share no rail, and cross only at right angles", () => {
    expect(sharedRails(floorLayout)).toEqual([]);
  });

  it("are the same however the configuration orders the factories", () => {
    expect(floorOf([...linesByZoneName].reverse()).tracks).toEqual(floorLayout.tracks);
  });
});

/** Laying hundreds of floors takes some seconds. */
const MANY_FLOORS_TIMEOUT_MS: number = 60_000;

/** A number of zones to link, and on how many of the floors so made tracks of one factory cross. */
interface ZoneChoice {
  factoryCount: number;
  floorCountWithCrossing: number;
}

/** Every way to choose `zoneCount` of the zones. */
function choicesOf(zoneNames: string[], zoneCount: number): string[][] {
  if (zoneCount === 0) {
    return [[]];
  }
  return zoneNames.flatMap((zoneName: string, zoneIndex: number) => choicesOf(zoneNames.slice(zoneIndex + 1), zoneCount - 1).map((otherZoneNames: string[]) => [zoneName, ...otherZoneNames]));
}

describe.each([
  { factoryCount: 2, floorCountWithCrossing: 0 },
  { factoryCount: 3, floorCountWithCrossing: 0 },
  { factoryCount: 4, floorCountWithCrossing: 0 },
  { factoryCount: 5, floorCountWithCrossing: 6 },
])("the tracks between any $factoryCount zones of a grid of three by three", ({ factoryCount, floorCountWithCrossing }: ZoneChoice) => {
  const zoneNames: string[] = ["A1", "B1", "C1", "A2", "B2", "C2", "A3", "B3", "C3"];
  const linesInTurn: LinesDrawnAs[] = [LinesDrawnAs.Rows, LinesDrawnAs.ColumnsDown, LinesDrawnAs.ColumnsUp];
  const floorLayoutsByName: Map<string, FloorLayout> = new Map();

  beforeAll(() => {
    for (const chosenZoneNames of choicesOf(zoneNames, factoryCount)) {
      linesInTurn.forEach((firstLinesDrawnAs: LinesDrawnAs, firstLinesPosition: number) => {
        const linesByZoneName: LinesByZoneName = chosenZoneNames.map((zoneName: string, position: number): LinesByZoneName[number] => [zoneName, linesInTurn[(position + firstLinesPosition) % linesInTurn.length]!]);
        floorLayoutsByName.set(`${chosenZoneNames.join(" ")} from ${firstLinesDrawnAs}`, floorOf(linesByZoneName));
      });
    }
  }, MANY_FLOORS_TIMEOUT_MS);

  /** What `faultsOf` finds on each floor, under the name of the floor; floors without any are left out. */
  function faultsByFloor(faultsOf: (floorLayout: FloorLayout) => string[]): string[] {
    return [...floorLayoutsByName].flatMap(([floorName, floorLayout]: [string, FloorLayout]) => faultsOf(floorLayout).map((fault: string) => `${floorName}: ${fault}`));
  }

  it("run through the two factories they link and no other", () => {
    expect(faultsByFloor(wrongFactoriesEntered)).toEqual([]);
  });

  it("share no rail, and cross only at right angles", () => {
    expect(faultsByFloor(sharedRails)).toEqual([]);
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
        ["A1", LinesDrawnAs.Rows],
        ["B1", LinesDrawnAs.ColumnsDown],
        ["B2", LinesDrawnAs.ColumnsUp],
      ],
    },
    {
      floorName: "an L around a factory of columns flowing up",
      linesByZoneName: [
        ["A1", LinesDrawnAs.ColumnsDown],
        ["B1", LinesDrawnAs.ColumnsUp],
        ["B2", LinesDrawnAs.Rows],
      ],
    },
    {
      floorName: "an L around a factory of rows",
      linesByZoneName: [
        ["A1", LinesDrawnAs.ColumnsUp],
        ["B1", LinesDrawnAs.Rows],
        ["B2", LinesDrawnAs.ColumnsDown],
      ],
    },
    { floorName: "a square", linesByZoneName: FLOORS["four factories in a square"]!.linesByZoneName },
    {
      floorName: "a square starting with columns",
      linesByZoneName: [
        ["A1", LinesDrawnAs.ColumnsUp],
        ["B1", LinesDrawnAs.Rows],
        ["A2", LinesDrawnAs.ColumnsDown],
        ["B2", LinesDrawnAs.ColumnsUp],
      ],
    },
    {
      floorName: "a square with rows at its two ends",
      linesByZoneName: [
        ["A1", LinesDrawnAs.Rows],
        ["B1", LinesDrawnAs.ColumnsDown],
        ["A2", LinesDrawnAs.ColumnsUp],
        ["B2", LinesDrawnAs.Rows],
      ],
    },
    {
      floorName: "a floor where one of them has to lead round a factory",
      linesByZoneName: [
        ["A1", LinesDrawnAs.ColumnsUp],
        ["C1", LinesDrawnAs.Rows],
        ["B2", LinesDrawnAs.ColumnsDown],
      ],
    },
  ])("do not cross each other on $floorName", ({ linesByZoneName }: Pick<FloorOfTracks, "linesByZoneName">) => {
    expect(crossingTracksOfOneFactory(floorOf(linesByZoneName))).toEqual([]);
  });

  it("do not cross each other where the first search for their routes finds no way", () => {
    const { floorConfiguration, floorSnapshot }: FloorConfigurationWithSnapshot = factoriesInZones([
      { zoneName: "C1", linesDrawnAs: LinesDrawnAs.ColumnsUp, lineCount: 1 },
      { zoneName: "A3", linesDrawnAs: LinesDrawnAs.Rows, lineCount: 4 },
      { zoneName: "B3", linesDrawnAs: LinesDrawnAs.ColumnsUp, lineCount: 1 },
      { zoneName: "D3", linesDrawnAs: LinesDrawnAs.ColumnsDown, lineCount: 4 },
      { zoneName: "C4", linesDrawnAs: LinesDrawnAs.ColumnsUp, lineCount: 5 },
    ]);
    expect(crossingTracksOfOneFactory(layoutFloor(floorConfiguration, floorSnapshot))).toEqual([]);
  });

  it("swap places inside it when they would cross in the order of the zones they lead to", () => {
    const floorLayout: FloorLayout = floorOf([
      ["B1", LinesDrawnAs.ColumnsUp],
      ["C1", LinesDrawnAs.Rows],
      ["A2", LinesDrawnAs.ColumnsDown],
    ]);
    const [stopXFromLeftZone, stopXFromRightZone]: number[] = ["A2", "B1"].map((otherFactoryKey: string) => {
      const trackLayout: TrackLayout = floorLayout.tracks.find(({ linkedFactoryKeys }: TrackLayout) => linkedFactoryKeys.includes("C1") && linkedFactoryKeys.includes(otherFactoryKey))!;
      return trackLayout.stops.find(({ factoryKey }: TrackStop) => factoryKey === "C1")!.at.x;
    });
    expect(stopXFromLeftZone).toBeGreaterThan(stopXFromRightZone!);
    expect(crossingTracksOfOneFactory(floorLayout)).toEqual([]);
  });
});

it("lays no track on a floor of one factory", () => {
  expect(floorOf([["B3", LinesDrawnAs.ColumnsDown]]).tracks).toEqual([]);
});
