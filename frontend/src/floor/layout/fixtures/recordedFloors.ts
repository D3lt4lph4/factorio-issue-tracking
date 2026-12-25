// The floors whose layout and drawing are recorded, by the name of their recording.
import type { FloorConfiguration } from "../../../api/generated/FloorConfiguration";
import type { FloorSnapshot } from "../../../api/generated/FloorSnapshot";
import { everyPartFloor, type FloorConfigurationWithSnapshot } from "./everyPartFloor";
import sampleFloorConfiguration from "./sampleFloorConfiguration.json";
import sampleFloor from "./sampleFloor.json";
import { stressSnapshot } from "./stressSnapshot";

const floorConfiguration = sampleFloorConfiguration as FloorConfiguration;

export const recordedFloors = {
  sample: { floorConfiguration, floorSnapshot: sampleFloor as FloorSnapshot },
  stress: { floorConfiguration, floorSnapshot: stressSnapshot(floorConfiguration) },
  threeFactories: everyPartFloor({ mainLines: true, columnsDown: true, columnsUp: true, ore: true }),
  mainAndColumnsDown: everyPartFloor({ mainLines: true, columnsDown: true, columnsUp: false, ore: false }),
  mainAndColumnsUp: everyPartFloor({ mainLines: true, columnsDown: false, columnsUp: true, ore: true }),
  columnsDownAndUp: everyPartFloor({ mainLines: false, columnsDown: true, columnsUp: true, ore: false }),
  columnsDownOnly: everyPartFloor({ mainLines: false, columnsDown: true, columnsUp: false, ore: false }),
  oreAndColumns: everyPartFloor({ mainLines: false, columnsDown: true, columnsUp: true, ore: true }),
} satisfies Record<string, FloorConfigurationWithSnapshot>;
