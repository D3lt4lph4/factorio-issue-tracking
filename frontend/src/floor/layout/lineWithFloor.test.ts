import { describe, expect, it } from "vitest";
import type { LineFloor } from "../../api/generated/LineFloor";
import { everyPartFloor } from "./fixtures/everyPartFloor";
import { KeptMainFactory } from "./fixtures/KeptMainFactory";
import type { FloorConfigurationWithSnapshot } from "./fixtures/madeUpFloor";
import { layoutFloor, type FloorLayout } from "./floorLayout";

describe("layoutFloor with a floor snapshot made from another configuration", (): void => {
  /** The made-up floor, and the entry of its line `design`, which has two stations, two exits and two parked tanks. */
  interface FloorWithDesignLine extends FloorConfigurationWithSnapshot {
    designFloor: LineFloor;
  }

  function floorWithDesignLine(): FloorWithDesignLine {
    const { floorConfiguration, floorSnapshot }: FloorConfigurationWithSnapshot = everyPartFloor({ mainFactory: KeptMainFactory.WithoutOre, columnsDown: false, columnsUp: false });
    return { floorConfiguration, floorSnapshot, designFloor: floorSnapshot.line_floors.find(({ key }: LineFloor): boolean => key === "design")! };
  }

  it("names the configured line the snapshot does not have", (): void => {
    const { floorConfiguration, floorSnapshot }: FloorWithDesignLine = floorWithDesignLine();
    floorSnapshot.line_floors = floorSnapshot.line_floors.filter(({ key }: LineFloor): boolean => key !== "design");
    expect((): FloorLayout => layoutFloor(floorConfiguration, floorSnapshot)).toThrow('the floor snapshot has no entry for the line "design"');
  });

  it("names the step of a missing station with its line", (): void => {
    const { floorConfiguration, floorSnapshot, designFloor }: FloorWithDesignLine = floorWithDesignLine();
    designFloor.station_floors.pop();
    expect((): FloorLayout => layoutFloor(floorConfiguration, floorSnapshot)).toThrow('no station "design::1" for the line "design"');
  });

  it("names the label of a missing exit with its line", (): void => {
    const { floorConfiguration, floorSnapshot, designFloor }: FloorWithDesignLine = floorWithDesignLine();
    designFloor.exit_counts.pop();
    expect((): FloorLayout => layoutFloor(floorConfiguration, floorSnapshot)).toThrow('no exit "design::exit-1" for the line "design"');
  });

  it("names the label of a missing parked tank with its line", (): void => {
    const { floorConfiguration, floorSnapshot, designFloor }: FloorWithDesignLine = floorWithDesignLine();
    designFloor.parked_tank_floors.pop();
    expect((): FloorLayout => layoutFloor(floorConfiguration, floorSnapshot)).toThrow('no parked tank "design::parked-1" for the line "design"');
  });

  it("names the label of a missing storage with its line", (): void => {
    const { floorConfiguration, floorSnapshot }: FloorWithDesignLine = floorWithDesignLine();
    floorSnapshot.line_floors.find(({ key }: LineFloor): boolean => key === "support")!.storage_floor = null;
    expect((): FloorLayout => layoutFloor(floorConfiguration, floorSnapshot)).toThrow('no storage "support::backlog" for the line "support"');
  });
});
