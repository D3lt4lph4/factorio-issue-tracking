import { describe, expect, it } from "vitest";
import { everyPartFloor } from "./fixtures/everyPartFloor";
import { layoutFloor } from "./floorLayout";

describe("layoutFloor with a floor snapshot made from another configuration", () => {
  /** The made-up floor, and the entry of its line `design`, which has two stations, two exits and two parked tanks. */
  function floorWithDesignLine() {
    const { factory, floorSnapshot } = everyPartFloor({ mainLines: true, columnsDown: false, columnsUp: false, ore: false });
    return { factory, floorSnapshot, designFloor: floorSnapshot.lines.find(({ key }) => key === "design")! };
  }

  it("names the configured line the snapshot does not have", () => {
    const { factory, floorSnapshot } = floorWithDesignLine();
    floorSnapshot.lines = floorSnapshot.lines.filter(({ key }) => key !== "design");
    expect(() => layoutFloor(factory, floorSnapshot)).toThrow('the floor snapshot has no entry for the line "design"');
  });

  it("names the line and the step of a missing station", () => {
    const { factory, floorSnapshot, designFloor } = floorWithDesignLine();
    designFloor.stations.pop();
    expect(() => layoutFloor(factory, floorSnapshot)).toThrow('no station "design::1" for the line "design"');
  });

  it("names the line and the label of a missing exit", () => {
    const { factory, floorSnapshot, designFloor } = floorWithDesignLine();
    designFloor.exits.pop();
    expect(() => layoutFloor(factory, floorSnapshot)).toThrow('no exit "design::exit-1" for the line "design"');
  });

  it("names the line and the label of a missing parked tank", () => {
    const { factory, floorSnapshot, designFloor } = floorWithDesignLine();
    designFloor.parked.pop();
    expect(() => layoutFloor(factory, floorSnapshot)).toThrow('no parked tank "design::parked-1" for the line "design"');
  });

  it("names the line and the label of a missing storage", () => {
    const { factory, floorSnapshot } = floorWithDesignLine();
    floorSnapshot.lines.find(({ key }) => key === "support")!.storage = null;
    expect(() => layoutFloor(factory, floorSnapshot)).toThrow('no storage "support::backlog" for the line "support"');
  });
});
