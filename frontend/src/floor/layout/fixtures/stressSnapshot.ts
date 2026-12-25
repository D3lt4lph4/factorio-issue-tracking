// A floor snapshot crowded with made-up work items, for measuring the layout and the drawn scene under load (300 items by default),
// with every configured storage holding as many again, which overflows it when its capacity is smaller.
import type { AgeTone } from "../../../api/generated/AgeTone";
import type { FloorConfiguration } from "../../../api/generated/FloorConfiguration";
import type { FloorItem } from "../../../api/generated/FloorItem";
import type { FloorSnapshot } from "../../../api/generated/FloorSnapshot";
import type { StationState } from "../../../api/generated/StationState";
import type { StoredItem } from "../../../api/generated/StoredItem";

const TONES: AgeTone[] = ["within", "within", "up_to_twice", "beyond"];

function stationState(itemCount: number, waitingItemCount: number, places: number): StationState {
  if (itemCount === 0) {
    return "starved";
  }
  return waitingItemCount >= places ? "bottleneck" : "running";
}

/** Items are dealt to the stations in turn, more to the later lines; each station's state follows from how many it holds. */
export function stressSnapshot(floorConfiguration: FloorConfiguration, count = 300): FloorSnapshot {
  const steps = floorConfiguration.lines.flatMap((line) => line.steps.map((step) => ({ line, step })));
  const held = steps.map(() => [] as FloorItem[]);
  for (let index = 0; index < count; index += 1) {
    const at = (index * 7 + Math.floor(index / steps.length)) % steps.length;
    const step = steps[at]!.step;
    held[at]!.push({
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
      work_item_deadline_status: "none",
      item_warnings: index % 11 === 0 ? [{ kind: "no_merge_request" }] : [],
      item_place: held[at]!.length < step.places ? "in_work" : "waiting",
      item_merge_requests: [],
    });
  }
  let cursor = 0;
  return {
    line_floors: floorConfiguration.lines.map((line) => ({
      key: line.key,
      station_floors: line.steps.map((step) => {
        const floorItems = held[cursor]!;
        cursor += 1;
        const waiting = Math.max(0, floorItems.length - step.places);
        const currentStationState = stationState(floorItems.length, waiting, step.places);
        return {
          step_label: step.label,
          station_state: currentStationState,
          belt_state: currentStationState === "bottleneck" ? "stopped" : "moving",
          floor_items: floorItems,
          work_item_count_lacking_requirement: floorItems.filter((item) => item.item_warnings.length > 0).length,
        };
      }),
      exit_counts: line.exits.map((exit) => ({ label: exit.label, work_item_count: 4 })),
      released_work_item_count: line.destination.kind === "ends_at" ? 40 : 0,
      silo: { loading_rocket: null, loading_rocket_items: [], launched_rockets: [], closed_work_item_count: line.destination.kind === "ends_at" ? 40 : 0 },
      spilled_items: [],
      parked_tank_floors: line.parked.map((parkedTank) => ({ ...parkedTank, stray_items: [] })),
      storage_floor: line.storage
        ? {
            name: line.storage.name,
            label: line.storage.label,
            capacity: line.storage.capacity,
            work_item_count: count,
            overflowing: line.storage.capacity !== null && count > line.storage.capacity,
            stored_items: Array.from({ length: count }, (_, index): StoredItem => ({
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
              item_warnings: [],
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
