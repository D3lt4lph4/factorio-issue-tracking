import type { WrittenFloorConfiguration } from "../../api/generated/WrittenFloorConfiguration";
import { withChangedLines } from "../line/withChangedLines";
import { standsInFactory } from "./factoryLines";

export interface FactoryRenaming {
  factoryIndex: number;
  newName: string;
}

/** The factory under its new name, with its lines and the ore it holds following. */
export function withRenamedFactory(writtenFloorConfiguration: WrittenFloorConfiguration, { factoryIndex, newName }: FactoryRenaming): WrittenFloorConfiguration {
  const { factories: writtenFactories, ore: writtenOre } = writtenFloorConfiguration;
  const earlierName = writtenFactories[factoryIndex]!.name;
  const writtenFloorConfigurationWithLinesFollowing = withChangedLines(writtenFloorConfiguration, (writtenLine) =>
    standsInFactory(writtenLine, earlierName) ? { ...writtenLine, factory: newName } : writtenLine,
  );
  return {
    ...writtenFloorConfigurationWithLinesFollowing,
    factories: writtenFactories.map((writtenFactory, index) => (index === factoryIndex ? { ...writtenFactory, name: newName } : writtenFactory)),
    ore: writtenOre?.factory.trim() === earlierName.trim() ? { factory: newName } : writtenOre,
  };
}
