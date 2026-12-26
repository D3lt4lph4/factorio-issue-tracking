/** One of the values a field can take, as the user reads it. */
export interface FieldChoice {
  /** Undefined when choosing it leaves the field out. */
  writtenValue: string | undefined;
  label: string;
}

/** The choices with what is written added when it is none of them, so that a fault is seen as it is written. */
export function choicesWithWritten(fieldChoices: FieldChoice[], currentValue: string | undefined): FieldChoice[] {
  if (fieldChoices.some(({ writtenValue }: FieldChoice): boolean => writtenValue === currentValue)) {
    return fieldChoices;
  }
  return [...fieldChoices, { writtenValue: currentValue, label: currentValue === undefined ? "" : `${currentValue} (unknown)` }];
}
