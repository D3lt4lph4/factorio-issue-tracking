// A floor snapshot crowded with made-up work items, for measuring the layout and the drawn scene under load (300 items by default),
// with every configured storage holding as many again, which overflows it when its capacity is smaller.
import type { FloorConfiguration } from "../../../api/generated/FloorConfiguration";
import type { FloorWorkItem } from "../../../api/generated/FloorWorkItem";
import type { FloorSnapshot } from "../../../api/generated/FloorSnapshot";
import type { Line } from "../../../api/generated/Line";
import type { Step } from "../../../api/generated/Step";
import type { StoredWorkItem } from "../../../api/generated/StoredWorkItem";
import { AgeTone } from "../../../api/servedList/AgeTone";
import { BeltState } from "../../../api/servedList/BeltState";
import { LineDestinationKind } from "../../../api/servedList/LineDestinationKind";
import { StationState } from "../../../api/servedList/StationState";
import { WorkItemDeadlineStatus } from "../../../api/servedList/WorkItemDeadlineStatus";
import { WorkItemPlace } from "../../../api/servedList/WorkItemPlace";
import { WorkItemWarningKind } from "../../../api/servedList/WorkItemWarningKind";
import type { Exit } from "../../../api/generated/Exit";
import type { ParkedTank } from "../../../api/generated/ParkedTank";
import type { LineFloor } from "../../../api/generated/LineFloor";
import type { StationFloor } from "../../../api/generated/StationFloor";
import type { ExitCount } from "../../../api/generated/ExitCount";
import type { ParkedFloor } from "../../../api/generated/ParkedFloor";

const TONES: AgeTone[] = [AgeTone.Within, AgeTone.Within, AgeTone.UpToTwice, AgeTone.Beyond];

function stationState(workItemCount: number, waitingWorkItemCount: number, placeCount: number): StationState {
  if (workItemCount === 0) {
    return StationState.Starved;
  }
  return waitingWorkItemCount >= placeCount ? StationState.Bottleneck : StationState.Running;
}

interface StepOfLine {
  line: Line;
  step: Step;
}

/** Items are dealt to the stations in turn, more to the later lines; each station's state follows from how many it holds. */
export function stressSnapshot(floorConfiguration: FloorConfiguration, workItemCount: number = 300): FloorSnapshot {
  const steps: StepOfLine[] = floorConfiguration.lines.flatMap((line: Line): StepOfLine[] => line.steps.map((step: Step): StepOfLine => ({ line, step })));
  const held: FloorWorkItem[][] = steps.map((): FloorWorkItem[] => [] as FloorWorkItem[]);
  for (let index: number = 0; index < workItemCount; index += 1) {
    const stepIndex: number = (index * 7 + Math.floor(index / steps.length)) % steps.length;
    const step: Step = steps[stepIndex]!.step;
    held[stepIndex]!.push({
      work_item_id: 100000 + index,
      iid: 1000 + index,
      project_path: "stress/project",
      title: `Stress item ${index}`,
      web_url: "https://gitlab.example/stress",
      assignees: [],
      feature_ids: [],
      client_key: null,
      days_in_step: (index % 9) + 0.5,
      expected_days: step.expected_days,
      age_tone: TONES[index % TONES.length]!,
      work_item_deadline_status: WorkItemDeadlineStatus.NoDeadline,
      work_item_warnings: index % 11 === 0 ? [{ kind: WorkItemWarningKind.NoMergeRequest }] : [],
      work_item_place: held[stepIndex]!.length < step.place_count ? WorkItemPlace.InWork : WorkItemPlace.Waiting,
      work_item_merge_requests: [],
    });
  }
  let heldIndex: number = 0;
  return {
    line_floors: floorConfiguration.lines.map((line: Line): LineFloor => ({
      key: line.key,
      station_floors: line.steps.map((step: Step): StationFloor => {
        const floorWorkItems: FloorWorkItem[] = held[heldIndex]!;
        heldIndex += 1;
        const waitingWorkItemCount: number = Math.max(0, floorWorkItems.length - step.place_count);
        const currentStationState: StationState = stationState(floorWorkItems.length, waitingWorkItemCount, step.place_count);
        return {
          step_label: step.label,
          station_state: currentStationState,
          belt_state: currentStationState === StationState.Bottleneck ? BeltState.Stopped : BeltState.Moving,
          floor_work_items: floorWorkItems,
          work_item_count_lacking_requirement: floorWorkItems.filter((workItem: FloorWorkItem): boolean => workItem.work_item_warnings.length > 0).length,
        };
      }),
      exit_counts: line.exits.map((exit: Exit): ExitCount => ({ label: exit.label, work_item_count: 4 })),
      released_work_item_count: line.destination.kind === LineDestinationKind.EndsAt ? 40 : 0,
      silo: { loading_rocket: null, loading_rocket_work_items: [], launched_rockets: [], closed_work_item_count: line.destination.kind === LineDestinationKind.EndsAt ? 40 : 0 },
      spilled_work_items: [],
      parked_tank_floors: line.parked_tanks.map((parkedTank: ParkedTank): ParkedFloor => ({ ...parkedTank, stray_work_items: [] })),
      storage_floor: line.storage
        ? {
            name: line.storage.name,
            label: line.storage.label,
            capacity: line.storage.capacity,
            work_item_count: workItemCount,
            is_overflowing: line.storage.capacity !== null && workItemCount > line.storage.capacity,
            stored_work_items: Array.from({ length: workItemCount }, (_: undefined, index: number): StoredWorkItem => ({
              work_item_id: 200000 + index,
              iid: 2000 + index,
              project_path: "stress/project",
              title: `Stored stress item ${index}`,
              web_url: "https://gitlab.example/stress",
              assignees: [],
              feature_ids: [],
              client_key: null,
              priority: index % 4 === 3 ? null : (index % 4) + 1,
              days_in_storage: index % 60,
              work_item_warnings: [],
            })),
          }
        : null,
    })),
    feature_progresses: [],
    released_work_item_count: 40,
    open_work_item_count: 0,
    parked_work_item_count: 0,
    off_floor_work_item_count: 0,
    ore_patches: [],
  };
}
