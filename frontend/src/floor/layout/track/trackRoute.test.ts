// The tracks as they lie on whole floors: the rules every floor must keep, whichever zones its factories stand in.
import { describe, expect, it } from "vitest";
import { factoriesInZones, type LinesDrawnAs } from "../fixtures/factoriesInZones";
import { groundOf, meetingOf, sidesOf } from "../fixtures/trackSides";
import { type FloorLayout, layoutFloor } from "../floorLayout";
import { overlaps } from "../geometry";

interface FloorOfTracks {
  linesByZoneName: LinesByZoneName;
  /** The pairs its tracks link, in the order of the chain. */
  linkedFactoryKeys: [string, string][];
}

type LinesByZoneName = [zoneName: string, linesDrawnAs: LinesDrawnAs][];

function floorOf(linesByZoneName: LinesByZoneName): FloorLayout {
  const { floorConfiguration, floorSnapshot } = factoriesInZones(linesByZoneName.map(([zoneName, linesDrawnAs]) => ({ zoneName, linesDrawnAs, lineCount: 2 })));
  return layoutFloor(floorConfiguration, floorSnapshot);
}

/** What breaks the rules of the tracks on a floor, one text per fault. */
function trackFaults({ tracks, factories }: FloorLayout): string[] {
  const sidesOfTracks = tracks.map(sidesOf);
  return tracks.flatMap(({ linkedFactoryKeys }, trackIndex) => {
    const trackName = linkedFactoryKeys.join("-");
    const trackSides = sidesOfTracks[trackIndex]!;
    const enteredFactoryKeys = factories.filter(({ rect }) => trackSides.some((trackSide) => overlaps(groundOf(trackSide), rect))).map(({ factoryKey }) => factoryKey);
    // The factories come in the order of their zones, the two of a track in the order of the chain.
    const entersOnlyItsFactories = enteredFactoryKeys.length === linkedFactoryKeys.length && linkedFactoryKeys.every((factoryKey) => enteredFactoryKeys.includes(factoryKey));
    const faults = entersOnlyItsFactories ? [] : [`${trackName} enters ${enteredFactoryKeys.join(", ")}`];
    const laterSides = sidesOfTracks.slice(trackIndex + 1).flat();
    // The sides next to each other of one track meet at their corner.
    const pairsOfOneTrack = trackSides.flatMap((trackSide, sideIndex) =>
      trackSides.slice(sideIndex + 2, sideIndex === 0 ? -1 : undefined).map((otherSide) => ({ trackSide, otherSide })),
    );
    const pairsOfTwoTracks = trackSides.flatMap((trackSide) => laterSides.map((otherSide) => ({ trackSide, otherSide })));
    const sharesGround = [...pairsOfOneTrack, ...pairsOfTwoTracks].some(({ trackSide, otherSide }) => meetingOf(trackSide, otherSide) === "sharedGround");
    return sharesGround ? [...faults, `${trackName} shares ground with a track`] : faults;
  });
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
  const floorLayout = floorOf(linesByZoneName);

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

/** Every way to choose `zoneCount` of the zones. */
function choicesOf(zoneNames: string[], zoneCount: number): string[][] {
  if (zoneCount === 0) {
    return [[]];
  }
  return zoneNames.flatMap((zoneName, zoneIndex) => choicesOf(zoneNames.slice(zoneIndex + 1), zoneCount - 1).map((otherZoneNames) => [zoneName, ...otherZoneNames]));
}

describe("the tracks between any zones of a grid of three by three", () => {
  const zoneNames = ["A1", "B1", "C1", "A2", "B2", "C2", "A3", "B3", "C3"];
  const linesInTurn: LinesDrawnAs[] = ["rows", "columnsDown", "columnsUp"];

  it.each([2, 3, 4, 5])("keep the same rules with %i factories", (factoryCount) => {
    const faultsByZones = choicesOf(zoneNames, factoryCount).flatMap((chosenZoneNames) =>
      linesInTurn.flatMap((_, firstLinesPosition) => {
        const floorLayout = floorOf(chosenZoneNames.map((zoneName, position) => [zoneName, linesInTurn[(position + firstLinesPosition) % linesInTurn.length]!]));
        return trackFaults(floorLayout).map((fault) => `${chosenZoneNames.join(" ")}: ${fault}`);
      }),
    );
    expect(faultsByZones).toEqual([]);
  });
});

it("lays no track on a floor of one factory", () => {
  expect(floorOf([["B3", "columnsDown"]]).tracks).toEqual([]);
});
