// A floor snapshot crowded with made-up work items, for measuring the layout and the drawn scene under load (300 items by default),
// with every configured storage holding as many again, which overflows it when its capacity is smaller.
import type { AgeTone } from "../../../api/generated/AgeTone";
import type { Factory } from "../../../api/generated/Factory";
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
export function stressSnapshot(factory: Factory, count = 300): FloorSnapshot {
  const steps = factory.lines.flatMap((line) => line.steps.map((step) => ({ line, step })));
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
      features: [],
      client: null,
      days_in_step: (index % 9) + 0.5,
      expected_days: step.expected_days,
      tone: TONES[index % TONES.length]!,
      schedule: "none",
      warnings: index % 11 === 0 ? [{ kind: "no_merge_request" }] : [],
      place: held[at]!.length < step.places ? "in_work" : "waiting",
      merge_requests: [],
    });
  }
  let cursor = 0;
  return {
    lines: factory.lines.map((line) => ({
      key: line.key,
      stations: line.steps.map((step) => {
        const items = held[cursor]!;
        cursor += 1;
        const waiting = Math.max(0, items.length - step.places);
        const state = stationState(items.length, waiting, step.places);
        return {
          step_label: step.label,
          state,
          belt: state === "bottleneck" ? "stopped" : "moving",
          items,
          lacking_requirement: items.filter((item) => item.warnings.length > 0).length,
        };
      }),
      exits: line.exits.map((exit) => ({ label: exit.label, count: 4 })),
      released: line.destination.kind === "ends_at" ? 40 : 0,
      silo: { loading: null, loading_items: [], launched: [], total: line.destination.kind === "ends_at" ? 40 : 0 },
      spilled: [],
      parked: line.parked.map((parkedTank) => ({ ...parkedTank, items: [] })),
      storage: line.storage
        ? {
            name: line.storage.name,
            label: line.storage.label,
            capacity: line.storage.capacity,
            count,
            overflowing: line.storage.capacity !== null && count > line.storage.capacity,
            items: Array.from({ length: count }, (_, index): StoredItem => ({
              work_item_id: 200000 + index,
              iid: 2000 + index,
              project_path: "stress/project",
              title: `Stored stress item ${index}`,
              web_url: "https://gitlab.example/stress",
              assignees: [],
              features: [],
              client: null,
              priority: index % 4 === 3 ? null : (index % 4) + 1,
              days_in_storage: index % 60,
              warnings: [],
            })),
          }
        : null,
    })),
    features: [],
    released: 40,
    open: 0,
    parked: 0,
    off_floor: 0,
    ore: [],
  };
}
