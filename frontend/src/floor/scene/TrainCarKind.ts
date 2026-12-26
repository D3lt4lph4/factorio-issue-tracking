import type { NamedMembers } from "../../namedMembers";

/** The cars a train is made of. */
export type TrainCarKind = "engine" | "wagon" | "tankWagon";
export const TrainCarKind: NamedMembers<TrainCarKind> = {
  Engine: "engine",
  Wagon: "wagon",
  TankWagon: "tankWagon",
};
