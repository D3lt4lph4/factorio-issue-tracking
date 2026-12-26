// The floors whose layout and drawing are recorded, by the name of their recording.
import type { FloorConfiguration } from "../../../api/generated/FloorConfiguration";
import type { FloorSnapshot } from "../../../api/generated/FloorSnapshot";
import { FactoryFlow } from "../../../api/servedList/FactoryFlow";
import { columnsWithExitsFloor } from "./columnsWithExitsFloor";
import { everyPartFloor } from "./everyPartFloor";
import { KeptMainFactory } from "./KeptMainFactory";
import type { FloorConfigurationWithSnapshot } from "./madeUpFloor";
import { RecordedFloorName } from "./RecordedFloorName";
import sampleFloorConfiguration from "./sampleFloorConfiguration.json";
import sampleFloor from "./sampleFloor.json";
import { rocketAndTrainColumnsFloor, rocketColumnAloneFloor, rocketColumnsLinkedFloor } from "./rocketColumnsFloors";
import { stressSnapshot } from "./stressSnapshot";

const floorConfiguration: FloorConfiguration = sampleFloorConfiguration as FloorConfiguration;

export const recordedFloors: Record<RecordedFloorName, FloorConfigurationWithSnapshot> = {
  [RecordedFloorName.Sample]: { floorConfiguration, floorSnapshot: sampleFloor as FloorSnapshot },
  [RecordedFloorName.Stress]: { floorConfiguration, floorSnapshot: stressSnapshot(floorConfiguration) },
  [RecordedFloorName.ThreeFactories]: everyPartFloor({ mainFactory: KeptMainFactory.WithOre, columnsDown: true, columnsUp: true }),
  [RecordedFloorName.MainAndColumnsDown]: everyPartFloor({ mainFactory: KeptMainFactory.WithoutOre, columnsDown: true, columnsUp: false }),
  [RecordedFloorName.MainAndColumnsUp]: everyPartFloor({ mainFactory: KeptMainFactory.WithOre, columnsDown: false, columnsUp: true }),
  [RecordedFloorName.ColumnsDownAndUp]: everyPartFloor({ mainFactory: KeptMainFactory.Absent, columnsDown: true, columnsUp: true }),
  [RecordedFloorName.ColumnsDownOnly]: everyPartFloor({ mainFactory: KeptMainFactory.Absent, columnsDown: true, columnsUp: false }),
  [RecordedFloorName.ColumnsWithExits]: columnsWithExitsFloor(),
  [RecordedFloorName.RocketColumnDownAlone]: rocketColumnAloneFloor(FactoryFlow.Down),
  [RecordedFloorName.RocketColumnUpAlone]: rocketColumnAloneFloor(FactoryFlow.Up),
  [RecordedFloorName.RocketAndTrainColumns]: rocketAndTrainColumnsFloor(),
  [RecordedFloorName.RocketColumnsLinked]: rocketColumnsLinkedFloor(),
};
