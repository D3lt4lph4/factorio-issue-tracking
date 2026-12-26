// Joins each configured line with what the floor snapshot says of it, once, so that nothing after it looks the snapshot up again.
import type { Exit } from "../../api/generated/Exit";
import type { ExitCount } from "../../api/generated/ExitCount";
import type { FloorConfiguration } from "../../api/generated/FloorConfiguration";
import type { FloorSnapshot } from "../../api/generated/FloorSnapshot";
import type { Line } from "../../api/generated/Line";
import type { LineFloor } from "../../api/generated/LineFloor";
import type { ParkedFloor } from "../../api/generated/ParkedFloor";
import type { ParkedTank } from "../../api/generated/ParkedTank";
import type { Silo } from "../../api/generated/Silo";
import type { StationFloor } from "../../api/generated/StationFloor";
import type { Step } from "../../api/generated/Step";
import type { StorageFloor } from "../../api/generated/StorageFloor";
import type { StrayWorkItem } from "../../api/generated/StrayWorkItem";
import { lineFloorOf } from "../lineFloorOf";

/** A step of a line with what its station holds. */
export interface StepWithFloor {
  step: Step;
  stationFloor: StationFloor;
}

/** An exit of a line with how many work items left by it. */
export interface ExitWithCount {
  exit: Exit;
  workItemCount: number;
}

/** A parked tank of a line with the work items set aside in it. */
export interface ParkedTankWithWorkItems {
  parkedTank: ParkedTank;
  /** The position of the tank among those of its line. */
  position: number;
  strayWorkItems: StrayWorkItem[];
}

/** A configured line joined with what the floor snapshot says of each of its parts. */
export interface LineWithFloor {
  line: Line;
  /** The position of the line in the configuration. */
  lineIndex: number;
  takesOnlyEmail: boolean;
  /** In the order of the steps. */
  stepsWithFloor: StepWithFloor[];
  /** Null for a line without a storage. */
  storageFloor: StorageFloor | null;
  exitsWithCount: ExitWithCount[];
  parkedTanksWithWorkItems: ParkedTankWithWorkItems[];
  spilledStrayWorkItems: StrayWorkItem[];
  silo: Silo;
  releasedWorkItemCount: number;
}

/** Every configured line with its floor, in the order of the configuration. Throws when the floor snapshot was made from another configuration. */
export function linesWithFloor(floorConfiguration: FloorConfiguration, floorSnapshot: FloorSnapshot): LineWithFloor[] {
  return floorConfiguration.lines.map((line: Line, lineIndex: number): LineWithFloor => {
    const lineFloor: LineFloor = sentFor(line, "entry", lineFloorOf(floorSnapshot, line.key));
    return lineWithFloor(line, lineIndex, lineFloor);
  });
}

function lineWithFloor(line: Line, lineIndex: number, lineFloor: LineFloor): LineWithFloor {
  return {
    line,
    lineIndex,
    takesOnlyEmail: line.only?.by_email === true,
    stepsWithFloor: line.steps.map((step: Step): StepWithFloor => {
      const stationFloor: StationFloor | undefined = lineFloor.station_floors.find(({ step_label }: StationFloor): boolean => step_label === step.label);
      return { step, stationFloor: sentFor(line, `station "${step.label}"`, stationFloor) };
    }),
    storageFloor: line.storage ? sentFor(line, `storage "${line.storage.label}"`, lineFloor.storage_floor) : null,
    exitsWithCount: line.exits.map((exit: Exit): ExitWithCount => {
      const exitCount: ExitCount | undefined = lineFloor.exit_counts.find(({ label }: ExitCount): boolean => label === exit.label);
      return { exit, workItemCount: sentFor(line, `exit "${exit.label}"`, exitCount).work_item_count };
    }),
    parkedTanksWithWorkItems: line.parked_tanks.map((parkedTank: ParkedTank, position: number): ParkedTankWithWorkItems => {
      const parkedFloor: ParkedFloor | undefined = lineFloor.parked_tank_floors.find(({ label }: ParkedFloor): boolean => label === parkedTank.label);
      return { parkedTank, position, strayWorkItems: sentFor(line, `parked tank "${parkedTank.label}"`, parkedFloor).stray_work_items };
    }),
    spilledStrayWorkItems: lineFloor.spilled_work_items,
    silo: lineFloor.silo,
    releasedWorkItemCount: lineFloor.released_work_item_count,
  };
}

/**
 * The part of the floor snapshot sent for a configured line. The back end sends one for everything it has configured, so a missing
 * one means the configuration was changed there after this page read it.
 */
function sentFor<Part>(line: Line, partName: string, part: Part | null | undefined): Part {
  if (part === null || part === undefined) {
    throw new Error(`the floor snapshot has no ${partName} for the line "${line.key}": the configuration changed on the server, reload the page`);
  }
  return part;
}
