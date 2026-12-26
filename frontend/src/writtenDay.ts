// The day of a date or an instant as it is written (`2026-12-19…`), not converted to a time zone.

const WRITTEN_DAY_LENGTH: number = "2026-12-19".length;

export function writtenDay(writtenDate: string): string {
  return writtenDate.slice(0, WRITTEN_DAY_LENGTH);
}
