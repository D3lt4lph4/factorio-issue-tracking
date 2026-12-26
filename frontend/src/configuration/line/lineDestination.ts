// Where the work items of a line go after its last step: into the line it feeds, or nowhere further.
import type { WrittenFloorConfiguration } from "../../api/generated/WrittenFloorConfiguration";
import type { WrittenLine } from "../../api/generated/WrittenLine";
import type { FieldChoice } from "../field/fieldChoice";
import { type KeyedLine, keyedLines, standsInFactory } from "../factory/factoryLines";
import { shownLineName } from "./shownLineName";

/** Makes the line feed another, or none. Only a line that ends has a final state and a vehicle: one that feeds another loses both. */
export function changeFedLine(writtenLine: WrittenLine, fedLineKey: string | undefined): void {
  writtenLine.feeds = fedLineKey;
  if (fedLineKey !== undefined) {
    writtenLine.ends_at = undefined;
    writtenLine.ships_by = undefined;
  }
}

/** The lines this one can feed, those of its own factory, and the choice of none. */
export function feedsFieldChoices(writtenFloorConfiguration: WrittenFloorConfiguration, { lineKey, writtenLine }: KeyedLine): FieldChoice[] {
  const otherKeyedLinesOfFactory: KeyedLine[] = keyedLines(writtenFloorConfiguration).filter(
    (otherKeyedLine: KeyedLine): boolean => otherKeyedLine.lineKey !== lineKey && standsInFactory(otherKeyedLine.writtenLine, writtenLine.factory ?? ""),
  );
  return [
    { writtenValue: undefined, label: "No line, it ends" },
    ...otherKeyedLinesOfFactory.map((otherKeyedLine: KeyedLine): FieldChoice => ({ writtenValue: otherKeyedLine.lineKey, label: shownLineName(otherKeyedLine) })),
  ];
}
