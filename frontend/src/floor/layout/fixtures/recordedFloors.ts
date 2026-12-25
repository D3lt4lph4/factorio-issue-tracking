// The floors whose layout and drawing are recorded, by the name of their recording.
import type { Factory } from "../../../api/generated/Factory";
import type { FloorSnapshot } from "../../../api/generated/FloorSnapshot";
import { everyPartFloor, type FactoryWithFloor } from "./everyPartFloor";
import sampleFactory from "./sampleFactory.json";
import sampleFloor from "./sampleFloor.json";
import { stressSnapshot } from "./stressSnapshot";

const factory = sampleFactory as Factory;

export const recordedFloors = {
  sample: { factory, floorSnapshot: sampleFloor as FloorSnapshot },
  stress: { factory, floorSnapshot: stressSnapshot(factory) },
  threeFactories: everyPartFloor({ mainLines: true, columnsDown: true, columnsUp: true, ore: true }),
  mainAndColumnsDown: everyPartFloor({ mainLines: true, columnsDown: true, columnsUp: false, ore: false }),
  mainAndColumnsUp: everyPartFloor({ mainLines: true, columnsDown: false, columnsUp: true, ore: true }),
  columnsDownAndUp: everyPartFloor({ mainLines: false, columnsDown: true, columnsUp: true, ore: false }),
  columnsDownOnly: everyPartFloor({ mainLines: false, columnsDown: true, columnsUp: false, ore: false }),
  oreAndColumns: everyPartFloor({ mainLines: false, columnsDown: true, columnsUp: true, ore: true }),
} satisfies Record<string, FactoryWithFloor>;
