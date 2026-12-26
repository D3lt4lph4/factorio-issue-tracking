// What the back end could not even read, or JavaScript would not send as written. Every rule of the product is checked by the back end alone.
import type { PlacedFault } from "../../api/generated/PlacedFault";
import type { WrittenFloorConfiguration } from "../../api/generated/WrittenFloorConfiguration";
import type { WrittenLine } from "../../api/generated/WrittenLine";
import { WHOLE_NUMBER_KEY_MESSAGE, isWholeNumberKey } from "../key/keyRefusal";
import { type Place, keyPlace } from "./place";
import type { WrittenStep } from "../../api/generated/WrittenStep";

/** The back end holds a count of places and a capacity in 32 bits. */
const LARGEST_READABLE_AMOUNT: number = 4_294_967_295;
const WHOLE_AMOUNT_MESSAGE: string = `write a whole number, from 0 to ${LARGEST_READABLE_AMOUNT}`;
const DAYS_MESSAGE: string = "write a number of days, for example 1.5";

export function unreadableFieldFaults(writtenFloorConfiguration: WrittenFloorConfiguration): PlacedFault[] {
  return [
    ...wholeNumberKeyFaults("lines", Object.keys(writtenFloorConfiguration.lines)),
    ...wholeNumberKeyFaults("clients", Object.keys(writtenFloorConfiguration.clients)),
    ...Object.entries(writtenFloorConfiguration.lines).flatMap(([lineKey, writtenLine]: [string, WrittenLine]): PlacedFault[] => unreadableNumberFaults(["lines", lineKey], writtenLine)),
  ];
}

function wholeNumberKeyFaults(sectionKey: keyof WrittenFloorConfiguration, keys: string[]): PlacedFault[] {
  return keys.filter(isWholeNumberKey).map((key: string): PlacedFault => ({ message: WHOLE_NUMBER_KEY_MESSAGE, place: keyPlace([sectionKey, key]) }));
}

function unreadableNumberFaults(linePlace: Place, writtenLine: WrittenLine): PlacedFault[] {
  const placedFaultsOfSteps: PlacedFault[] = writtenLine.steps.flatMap((writtenStep: WrittenStep, stepIndex: number): PlacedFault[] => {
    const stepPlace: Place = [...linePlace, "steps", stepIndex];
    return [
      ...(isReadableAmount(writtenStep.place_count) ? [] : [{ message: WHOLE_AMOUNT_MESSAGE, place: [...stepPlace, "place_count"] }]),
      ...(Number.isFinite(writtenStep.expected_days) ? [] : [{ message: DAYS_MESSAGE, place: [...stepPlace, "expected_days"] }]),
    ];
  });
  const storageCapacity: number | undefined = writtenLine.storage?.capacity;
  if (storageCapacity === undefined || isReadableAmount(storageCapacity)) {
    return placedFaultsOfSteps;
  }
  return [...placedFaultsOfSteps, { message: WHOLE_AMOUNT_MESSAGE, place: [...linePlace, "storage", "capacity"] }];
}

function isReadableAmount(amount: number): boolean {
  return Number.isInteger(amount) && amount >= 0 && amount <= LARGEST_READABLE_AMOUNT;
}
