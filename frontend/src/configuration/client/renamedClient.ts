import type { WrittenFloorConfiguration } from "../../api/generated/WrittenFloorConfiguration";
import { type KeyRenaming, withRenamedKey } from "../key/renamedKey";
import { withChangedLines } from "../line/withChangedLines";

/** The client under its new key, at the same place in the order, with the lines that are only for it following. */
export function withRenamedClient(writtenFloorConfiguration: WrittenFloorConfiguration, keyRenaming: KeyRenaming): WrittenFloorConfiguration {
  const writtenFloorConfigurationWithLinesFollowing: WrittenFloorConfiguration = withChangedLines(writtenFloorConfiguration, (writtenLine) =>
    writtenLine.only?.client === keyRenaming.earlierKey ? { ...writtenLine, only: { ...writtenLine.only, client: keyRenaming.newKey } } : writtenLine,
  );
  return { ...writtenFloorConfigurationWithLinesFollowing, clients: withRenamedKey(writtenFloorConfiguration.clients, keyRenaming) };
}
