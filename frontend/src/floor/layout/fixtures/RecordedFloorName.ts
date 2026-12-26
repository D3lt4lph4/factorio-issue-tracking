import type { NamedMembers } from "../../../namedMembers";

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
export const RecordedFloorName: NamedMembers<RecordedFloorName> = {
  Sample: "sample",
  Stress: "stress",
  ThreeFactories: "threeFactories",
  MainAndColumnsDown: "mainAndColumnsDown",
  MainAndColumnsUp: "mainAndColumnsUp",
  ColumnsDownAndUp: "columnsDownAndUp",
  ColumnsDownOnly: "columnsDownOnly",
  ColumnsWithExits: "columnsWithExits",
  RocketColumnDownAlone: "rocketColumnDownAlone",
  RocketColumnUpAlone: "rocketColumnUpAlone",
  RocketAndTrainColumns: "rocketAndTrainColumns",
  RocketColumnsLinked: "rocketColumnsLinked",
};
