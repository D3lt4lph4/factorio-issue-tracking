import type { WrittenFloorConfiguration } from "../../api/generated/WrittenFloorConfiguration";
import { type KeyRenaming, withRenamedKey } from "../key/renamedKey";
import { withChangedLines } from "./withChangedLines";
import type { WrittenLine } from "../../api/generated/WrittenLine";
import type { WrittenCheck } from "../../api/generated/WrittenCheck";

/** The line under its new key, at the same place in the order, with the lines that feed it and the checks that apply to it following. */
export function withRenamedLine(writtenFloorConfiguration: WrittenFloorConfiguration, keyRenaming: KeyRenaming): WrittenFloorConfiguration {
  const { earlierKey, newKey }: KeyRenaming = keyRenaming;
  const writtenFloorConfigurationWithFeedsFollowing: WrittenFloorConfiguration = withChangedLines(writtenFloorConfiguration, (writtenLine: WrittenLine): WrittenLine =>
    writtenLine.feeds === earlierKey ? { ...writtenLine, feeds: newKey } : writtenLine,
  );
  return {
    ...writtenFloorConfigurationWithFeedsFollowing,
    lines: withRenamedKey(writtenFloorConfigurationWithFeedsFollowing.lines, keyRenaming),
    checks: writtenFloorConfiguration.checks.map((writtenCheck: WrittenCheck): WrittenCheck => (writtenCheck.applies_to === earlierKey ? { ...writtenCheck, applies_to: newKey } : writtenCheck)),
  };
}
