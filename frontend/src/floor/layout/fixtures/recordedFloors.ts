// The floors whose layout and drawing are recorded, by the name of their recording.
import type { FloorConfiguration } from "../../../api/generated/FloorConfiguration";
import type { FloorSnapshot } from "../../../api/generated/FloorSnapshot";
import { columnsWithExitsFloor } from "./columnsWithExitsFloor";
import { everyPartFloor } from "./everyPartFloor";
import type { FloorConfigurationWithSnapshot } from "./madeUpFloor";
import sampleFloorConfiguration from "./sampleFloorConfiguration.json";
import sampleFloor from "./sampleFloor.json";
import { rocketAndTrainColumnsFloor, rocketColumnAloneFloor, rocketColumnsLinkedFloor } from "./rocketColumnsFloors";
import { stressSnapshot } from "./stressSnapshot";

const floorConfiguration: FloorConfiguration = sampleFloorConfiguration as FloorConfiguration;

/** Each names the files holding what was recorded of the floor. */
export type RecordedFloorName =
  | "sample"
  | "stress"
  | "threeFactories"
  | "mainAndColumnsDown"
  | "mainAndColumnsUp"
  | "columnsDownAndUp"
  | "columnsDownOnly"
  | "columnsWithExits"
  | "rocketColumnDownAlone"
  | "rocketColumnUpAlone"
  | "rocketAndTrainColumns"
  | "rocketColumnsLinked";

export const recordedFloors: Record<RecordedFloorName, FloorConfigurationWithSnapshot> = {
  sample: { floorConfiguration, floorSnapshot: sampleFloor as FloorSnapshot },
  stress: { floorConfiguration, floorSnapshot: stressSnapshot(floorConfiguration) },
  threeFactories: everyPartFloor({ mainFactory: "withOre", columnsDown: true, columnsUp: true }),
  mainAndColumnsDown: everyPartFloor({ mainFactory: "withoutOre", columnsDown: true, columnsUp: false }),
  mainAndColumnsUp: everyPartFloor({ mainFactory: "withOre", columnsDown: false, columnsUp: true }),
  columnsDownAndUp: everyPartFloor({ mainFactory: "absent", columnsDown: true, columnsUp: true }),
  columnsDownOnly: everyPartFloor({ mainFactory: "absent", columnsDown: true, columnsUp: false }),
  columnsWithExits: columnsWithExitsFloor(),
  rocketColumnDownAlone: rocketColumnAloneFloor("down"),
  rocketColumnUpAlone: rocketColumnAloneFloor("up"),
  rocketAndTrainColumns: rocketAndTrainColumnsFloor(),
  rocketColumnsLinked: rocketColumnsLinkedFloor(),
};
