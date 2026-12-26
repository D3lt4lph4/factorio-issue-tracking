// What the page offers for the vehicle and the group of a line, by the factory it stands in and by where its work items go.
import type { WrittenFloorConfiguration } from "../../api/generated/WrittenFloorConfiguration";
import type { WrittenLine } from "../../api/generated/WrittenLine";
import { Shipping } from "../../api/servedList/Shipping";
import { standsInFactoryOfColumns } from "../factory/factoryOfColumns";
import type { FieldChoice } from "../field/fieldChoice";

const ROCKET_BY_DEFAULT: FieldChoice = { writtenValue: undefined, label: "Rocket" };
const NO_VEHICLE: FieldChoice = { writtenValue: undefined, label: "None" };
const WRITTEN_ROCKET: FieldChoice = { writtenValue: Shipping.Rocket, label: "Rocket" };
const TRAIN: FieldChoice = { writtenValue: Shipping.Train, label: "Train" };

/** Only a line that ends chooses its vehicle. One written on a line that feeds another is shown all the same, so that it can be taken away. */
export function showsVehicle(writtenLine: WrittenLine): boolean {
  return !feedsAnother(writtenLine) || writtenLine.ships_by !== undefined;
}

/** Only a column stands in a group. One written on a line of a factory of rows is shown all the same, so that it can be taken away. */
export function showsGroup(writtenFloorConfiguration: WrittenFloorConfiguration, writtenLine: WrittenLine): boolean {
  return standsInFactoryOfColumns(writtenFloorConfiguration, writtenLine) || writtenLine.group !== undefined;
}

/** The vehicle as the field shows it: on a line that ends, `rocket` is what is meant when nothing is written, and is shown as that. */
export function shownVehicle(writtenLine: WrittenLine): string | undefined {
  const isRocketOfEndingLine: boolean = writtenLine.ships_by === Shipping.Rocket && !feedsAnother(writtenLine);
  return isRocketOfEndingLine ? undefined : writtenLine.ships_by;
}

/** The vehicles the line can have, and the one it has when it can no longer have it: that one stays readable until another is chosen. */
export function vehicleFieldChoices(writtenFloorConfiguration: WrittenFloorConfiguration, writtenLine: WrittenLine): FieldChoice[] {
  const possibleFieldChoices: FieldChoice[] = possibleVehicles(writtenFloorConfiguration, writtenLine);
  const writtenFieldChoice: FieldChoice | undefined = [WRITTEN_ROCKET, TRAIN].find(({ writtenValue }: FieldChoice): boolean => writtenValue === shownVehicle(writtenLine));
  if (writtenFieldChoice === undefined || possibleFieldChoices.includes(writtenFieldChoice)) {
    return possibleFieldChoices;
  }
  return [...possibleFieldChoices, writtenFieldChoice];
}

/** Why the line cannot have every vehicle; undefined when it can. */
export function vehicleHint(writtenFloorConfiguration: WrittenFloorConfiguration, writtenLine: WrittenLine): string | undefined {
  if (feedsAnother(writtenLine)) {
    return "Only a line that ends has a vehicle.";
  }
  if (!standsInFactoryOfColumns(writtenFloorConfiguration, writtenLine)) {
    return "Train only in a factory that flows down or up: a limit of the drawing.";
  }
  return undefined;
}

function possibleVehicles(writtenFloorConfiguration: WrittenFloorConfiguration, writtenLine: WrittenLine): FieldChoice[] {
  if (feedsAnother(writtenLine)) {
    return [NO_VEHICLE];
  }
  return standsInFactoryOfColumns(writtenFloorConfiguration, writtenLine) ? [ROCKET_BY_DEFAULT, TRAIN] : [ROCKET_BY_DEFAULT];
}

function feedsAnother(writtenLine: WrittenLine): boolean {
  return writtenLine.feeds !== undefined;
}
