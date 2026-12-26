import type { WrittenFactory } from "../../api/generated/WrittenFactory";

const COLUMN_LETTERS: string[] = [..."ABCDEFGHIJKLMNOPQRSTUVWXYZ"];

/** A factory with a name no other has, in a zone no other stands in. */
export function newFactory(writtenFactories: WrittenFactory[]): WrittenFactory {
  return { name: unusedFactoryName(writtenFactories), zone: freeZone(writtenFactories) };
}

function unusedFactoryName(writtenFactories: WrittenFactory[]): string {
  const takenNames: string[] = writtenFactories.map((writtenFactory: WrittenFactory): string => writtenFactory.name.trim().toLowerCase());
  let factoryNumber: number = writtenFactories.length + 1;
  while (takenNames.includes(`factory ${factoryNumber}`)) {
    factoryNumber += 1;
  }
  return `Factory ${factoryNumber}`;
}

/** The first free from left to right, then from top to bottom. */
function freeZone(writtenFactories: WrittenFactory[]): string {
  const takenZones: string[] = writtenFactories.map((writtenFactory: WrittenFactory): string => writtenFactory.zone.trim().toUpperCase());
  let rowNumber: number = 1;
  while (true) {
    const freeColumnLetter: string | undefined = COLUMN_LETTERS.find((columnLetter: string): boolean => !takenZones.includes(`${columnLetter}${rowNumber}`));
    if (freeColumnLetter !== undefined) {
      return `${freeColumnLetter}${rowNumber}`;
    }
    rowNumber += 1;
  }
}
