// The names of the exits of columns as they are drawn: the texts themselves, wrapped, are measured against everything drawn near them.
import { type Bounds, type Container, type ContainerChild, Text } from "pixi.js";
import { afterEach, beforeAll, describe, expect, it, vi } from "vitest";
import type { Line } from "../../api/generated/Line";
import { StepRequirement } from "../../api/servedList/StepRequirement";
import type { FloorConfigurationWithSnapshot } from "../layout/fixtures/madeUpFloor";
import { RecordedFloorName } from "../layout/fixtures/RecordedFloorName";
import { recordedFloors } from "../layout/fixtures/recordedFloors";
import { layoutFloor } from "../layout/floorLayout";
import { overlaps, type Rect } from "../layout/geometry";
import { Chest } from "./Chest";
import { withTroubledStations } from "./fixtures/changedFloors";
import { type SceneWithoutRenderer, sceneWithoutRenderer } from "./fixtures/sceneWithoutRenderer";
import { Machine } from "./Machine";
import { StationBlock } from "./StationBlock";
import { TrainPlatform } from "./TrainPlatform";
import type { Step } from "../../api/generated/Step";
import type { Exit } from "../../api/generated/Exit";

/** On the stage, in pixels of the view. */
function boundsOf(displayObject: Container): Rect {
  const { x, y, width, height }: Bounds = displayObject.getBounds();
  return { x, y, w: width, h: height };
}

function drawnWithin(displayObject: Container): Container[] {
  return [displayObject, ...displayObject.children.flatMap(drawnWithin)];
}

/** The recorded floor, its stations with a name reaching beyond their machine and with work items lacking what their step requires: texts above and below each machine. */
function columnsWithExitsAndStationTexts(): FloorConfigurationWithSnapshot {
  const { floorConfiguration }: FloorConfigurationWithSnapshot = recordedFloors[RecordedFloorName.ColumnsWithExits];
  const { floorSnapshot }: FloorConfigurationWithSnapshot = withTroubledStations(recordedFloors[RecordedFloorName.ColumnsWithExits]);
  const lines: Line[] = floorConfiguration.lines.map((line: Line): Line => ({
    ...line,
    steps: line.steps.map((step: Step): Step => ({ ...step, name: "Validation of the answer", requires: [StepRequirement.MergeRequest, StepRequirement.Reviewer] })),
  }));
  return { floorConfiguration: { ...floorConfiguration, lines }, floorSnapshot };
}

/** The names of the exits of the floor, and the chests, stations and platforms they must stay clear of, each with its own texts. */
async function drawnColumnsWithExits(): Promise<{ exitNameTexts: Text[]; surroundings: Container[] }> {
  const { floorConfiguration, floorSnapshot }: FloorConfigurationWithSnapshot = columnsWithExitsAndStationTexts();
  const scene: SceneWithoutRenderer = await sceneWithoutRenderer({ viewSize: { width: 1280, height: 800 }, reducedMotion: true });
  scene.floorScene.show(layoutFloor(floorConfiguration, floorSnapshot), { travels: [], appearingWorkItemIds: [], vanishingWorkItemIds: [] });
  scene.tick(0);
  const drawnObjects: Container[] = drawnWithin(scene.stage);
  const exitNames: Set<string> = new Set(floorConfiguration.lines.flatMap((line: Line): string[] => line.exits.map((exit: Exit): string => exit.name)));
  const exitNameTexts: Text[] = drawnObjects.filter((drawnObject: Container): drawnObject is Text => drawnObject instanceof Text && exitNames.has(drawnObject.text));
  const chestCrates: ContainerChild[] = drawnObjects.filter((drawnObject: Container): drawnObject is Chest => drawnObject instanceof Chest).map((chest: Chest): ContainerChild => chest.children[0]!);
  const solids: (TrainPlatform | Machine | StationBlock)[] = drawnObjects.filter((drawnObject: Container): drawnObject is TrainPlatform | Machine | StationBlock => drawnObject instanceof Machine || drawnObject instanceof StationBlock || drawnObject instanceof TrainPlatform);
  return { exitNameTexts, surroundings: [...chestCrates, ...solids] };
}

describe("the names of the exits of columns", (): void => {
  let exitNameTexts: Text[] = [];
  let surroundings: Container[] = [];

  beforeAll(async (): Promise<void> => {
    ({ exitNameTexts, surroundings } = await drawnColumnsWithExits());
  });

  afterEach((): void => {
    vi.unstubAllGlobals();
  });

  it("are drawn one per exit", (): void => {
    // In each of the two factories of the floor, columns of three, two and one exit.
    const EXIT_COUNT: number = 2 * (3 + 2 + 1);
    expect(exitNameTexts).toHaveLength(EXIT_COUNT);
  });

  it("overlap nothing drawn around them", (): void => {
    for (const exitNameText of exitNameTexts) {
      // A name lies on the shadow of its own chest, on every line.
      const otherSurroundings: Container[] = surroundings.filter((surrounding: Container): boolean => surrounding.parent !== exitNameText.parent);
      const overlapped: Container[] = otherSurroundings.filter((surrounding: Container): boolean => overlaps(boundsOf(surrounding), boundsOf(exitNameText)));
      expect(overlapped.map((surrounding: Container): string => surrounding.constructor.name), exitNameText.text).toEqual([]);
    }
  });

  it("overlap no other name of an exit", (): void => {
    for (const exitNameText of exitNameTexts) {
      const overlapped: Text[] = exitNameTexts.filter((otherText: Text): boolean => otherText !== exitNameText && overlaps(boundsOf(otherText), boundsOf(exitNameText)));
      expect(overlapped.map((otherText: Text): string => otherText.text), exitNameText.text).toEqual([]);
    }
  });
});
