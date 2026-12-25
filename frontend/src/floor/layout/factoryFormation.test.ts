import { describe, expect, it } from "vitest";
import type { Line } from "../../api/generated/Line";
import { formFactories } from "./factoryFormation";
import { everyPartFloor } from "./fixtures/everyPartFloor";
import { lineTree } from "./lineTree";
import { linesWithFloor } from "./lineWithFloor";

const { floorConfiguration, floorSnapshot } = everyPartFloor({ mainLines: true, columnsDown: true, columnsUp: true, ore: false });

/** The factories formed once every configured line is changed by `changedLine`. */
function formedAfterChange(changedLine: (line: Line) => Line) {
  const changedFloorConfiguration = { ...floorConfiguration, lines: floorConfiguration.lines.map(changedLine) };
  return formFactories(changedFloorConfiguration.lines, lineTree(linesWithFloor(changedFloorConfiguration, floorSnapshot)));
}

function withGroup(line: Line, group: string | null): Line {
  return line.ships_by === "train" ? { ...line, group } : line;
}

const columnFactoryKeysOf = ({ formedColumnFactories }: ReturnType<typeof formFactories>) => formedColumnFactories.map(({ factoryKey }) => factoryKey);

describe("formFactories", () => {
  it("puts every line in exactly one factory", () => {
    const { formedMainFactory, formedColumnFactories } = formedAfterChange((line) => line);
    const columnLineKeys = formedColumnFactories.flatMap(({ columnLinesWithFloor }) => columnLinesWithFloor.map(({ line }) => line.key));
    expect([...formedMainFactory.lineKeys, ...columnLineKeys].sort()).toEqual(floorConfiguration.lines.map((line) => line.key).sort());
  });

  it("identifies a column factory by the name it shows", () => {
    expect(columnFactoryKeysOf(formedAfterChange((line) => line))).toEqual(["By train", "From us"]);
  });

  it("keeps the key of a factory when its columns change direction", () => {
    const formedFlowing = (columnFlow: Line["flows"]) =>
      formedAfterChange((line) => (line.ships_by === "train" ? { ...withGroup(line, "Clients"), flows: columnFlow } : line));
    expect(columnFactoryKeysOf(formedFlowing("down"))).toEqual(["Clients"]);
    expect(columnFactoryKeysOf(formedFlowing("up"))).toEqual(["Clients"]);
  });

  it("gives two factories showing the same name two keys", () => {
    const formedFactories = formedAfterChange((line) => withGroup(line, "Clients"));
    expect(formedFactories.formedColumnFactories.map(({ factoryName }) => factoryName)).toEqual(["Clients", "Clients"]);
    expect(columnFactoryKeysOf(formedFactories)).toEqual(["Clients", "Clients 2"]);
  });

  it("keeps the key of the main factory for the main factory", () => {
    const formedFactories = formedAfterChange((line) => withGroup(line, "main"));
    expect(formedFactories.formedMainFactory.factoryKey).toBe("main");
    expect(columnFactoryKeysOf(formedFactories)).toEqual(["main 2", "main 3"]);
  });
});
