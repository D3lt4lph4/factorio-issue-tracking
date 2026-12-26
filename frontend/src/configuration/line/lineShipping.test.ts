import { describe, expect, it } from "vitest";
import type { WrittenLine } from "../../api/generated/WrittenLine";
import { Shipping } from "../../api/servedList/Shipping";
import { twoFactoryConfiguration } from "../fixtures/twoFactoryConfiguration";
import { showsGroup, showsVehicle, shownVehicle, vehicleFieldChoices, vehicleHint } from "./lineShipping";
import { newLine } from "./newLine";
import type { FieldChoice } from "../field/fieldChoice";

/** In the tests, the factory `Main` is one of rows and `Clients` one of columns. */
function rowLine(partialWrittenLine: Partial<WrittenLine> = {}): WrittenLine {
  return { ...newLine("Main"), ...partialWrittenLine };
}

function columnLine(partialWrittenLine: Partial<WrittenLine> = {}): WrittenLine {
  return { ...newLine("Clients"), ...partialWrittenLine };
}

function offeredVehicles(writtenLine: WrittenLine): string[] {
  return vehicleFieldChoices(twoFactoryConfiguration(), writtenLine).map(({ label }: FieldChoice): string => label);
}

describe("the vehicle", (): void => {
  it("is a rocket or a train for a line of a factory of columns", (): void => {
    expect(offeredVehicles(columnLine())).toEqual(["Rocket", "Train"]);
  });

  it("cannot be a train for a line of a factory of rows", (): void => {
    expect(offeredVehicles(rowLine())).toEqual(["Rocket"]);
  });

  it("stays readable when it is a train and the factory became one of rows", (): void => {
    expect(offeredVehicles(rowLine({ ships_by: Shipping.Train }))).toEqual(["Rocket", "Train"]);
  });

  it("is not shown for a line that feeds another", (): void => {
    expect(showsVehicle(columnLine({ feeds: "development" }))).toBe(false);
  });

  it.each([
    [Shipping.Rocket, "Rocket"],
    [Shipping.Train, "Train"],
  ])("can be taken away when a line that feeds another says %s", (writtenVehicle: Shipping, label: string): void => {
    const writtenLine: WrittenLine = columnLine({ feeds: "development", ships_by: writtenVehicle });
    expect(showsVehicle(writtenLine)).toBe(true);
    expect(offeredVehicles(writtenLine)).toEqual(["None", label]);
  });

  it("is shown as the rocket meant by default when a line that ends says so", (): void => {
    expect(shownVehicle(rowLine({ ships_by: Shipping.Rocket }))).toBeUndefined();
  });
});

describe("the reason beside the vehicle", (): void => {
  it("tells that a train needs a factory of columns", (): void => {
    expect(vehicleHint(twoFactoryConfiguration(), rowLine())).toContain("a limit of the drawing");
  });

  it("is absent where every vehicle is possible", (): void => {
    expect(vehicleHint(twoFactoryConfiguration(), columnLine())).toBeUndefined();
  });
});

describe("the group", (): void => {
  it.each([undefined, Shipping.Train])("is offered for a column whose vehicle is written as %s", (writtenVehicle: Shipping | undefined): void => {
    expect(showsGroup(twoFactoryConfiguration(), columnLine({ ships_by: writtenVehicle }))).toBe(true);
  });

  it("is not offered for a line of a factory of rows", (): void => {
    expect(showsGroup(twoFactoryConfiguration(), rowLine())).toBe(false);
  });

  it("stays shown when it is written and the factory became one of rows", (): void => {
    expect(showsGroup(twoFactoryConfiguration(), rowLine({ group: "From us" }))).toBe(true);
  });
});
