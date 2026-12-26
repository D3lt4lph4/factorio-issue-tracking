import type { WrittenFloorConfiguration } from "../../api/generated/WrittenFloorConfiguration";
import { withChangedLines } from "../line/withChangedLines";
import { standsInFactory } from "./factoryLines";
import type { WrittenLine } from "../../api/generated/WrittenLine";
import type { WrittenFactory } from "../../api/generated/WrittenFactory";

export interface FactoryRenaming {
  factoryIndex: number;
  newName: string;
}

/** The factory under its new name, with its lines and the ore it holds following. */
export function withRenamedFactory(writtenFloorConfiguration: WrittenFloorConfiguration, { factoryIndex, newName }: FactoryRenaming): WrittenFloorConfiguration {
  const { factories: writtenFactories, ore: writtenOre }: WrittenFloorConfiguration = writtenFloorConfiguration;
  const earlierName: string = writtenFactories[factoryIndex]!.name;
  const writtenFloorConfigurationWithLinesFollowing: WrittenFloorConfiguration = withChangedLines(writtenFloorConfiguration, (writtenLine: WrittenLine): WrittenLine =>
    standsInFactory(writtenLine, earlierName) ? { ...writtenLine, factory: newName } : writtenLine,
  );
  return {
    ...writtenFloorConfigurationWithLinesFollowing,
    factories: writtenFactories.map((writtenFactory: WrittenFactory, index: number): WrittenFactory => (index === factoryIndex ? { ...writtenFactory, name: newName } : writtenFactory)),
    ore: writtenOre?.factory.trim() === earlierName.trim() ? { factory: newName } : writtenOre,
  };
}
