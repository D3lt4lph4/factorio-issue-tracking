import type { WrittenLineOnly } from "../../api/generated/WrittenLineOnly";

/** The restriction after a change; undefined once it restricts nothing, since the back end refuses one that restricts nothing. */
export function changedLineRestriction(writtenLineOnly: WrittenLineOnly | undefined, writtenLineOnlyChange: Partial<WrittenLineOnly>): WrittenLineOnly | undefined {
  const changedWrittenLineOnly: WrittenLineOnly = { no_other_category: false, ...writtenLineOnly, ...writtenLineOnlyChange };
  const restrictsNothing: boolean = changedWrittenLineOnly.client === undefined && changedWrittenLineOnly.by_email === undefined && !changedWrittenLineOnly.no_other_category;
  return restrictsNothing ? undefined : changedWrittenLineOnly;
}
