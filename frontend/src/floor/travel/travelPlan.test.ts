import { describe, expect, it } from "vitest";
import type { Factory } from "../../api/generated/Factory";
import type { FloorSnapshot } from "../../api/generated/FloorSnapshot";
import sampleFactory from "../layout/fixtures/sampleFactory.json";
import sampleFloor from "../layout/fixtures/sampleFloor.json";
import { layoutFloor } from "../layout/floorLayout";
import { arrivalTravels, reloadTravels } from "./travelPlan";

const factory = sampleFactory as Factory;
const snapshot = sampleFloor as FloorSnapshot;
const layout = layoutFloor(factory, snapshot);

function station(of: FloorSnapshot, label: string) {
  return of.line_floors.flatMap((line) => line.station_floors).find((candidate) => candidate.step_label === label)!;
}

describe("arrivalTravels", () => {
  it("slides every item a short way along its row into its spot, staggered", () => {
    const travels = arrivalTravels(layout);
    expect(travels).toHaveLength(layout.items.length);
    for (const travel of travels) {
      const placed = layout.items.find((each) => each.item.work_item_id === travel.workItemId)!;
      expect(travel.path.at(-1)).toEqual(placed.centre);
      expect(travel.path[0]!.x).toBeLessThan(placed.centre.x);
      expect(travel.path[0]!.x).toBeGreaterThan(placed.centre.x - 2.5);
    }
    const delays = travels.map((travel) => travel.delayMs);
    expect(Math.max(...delays)).toBeGreaterThan(0);
    expect(Math.max(...delays)).toBeLessThanOrEqual(700);
  });
});

describe("reloadTravels", () => {
  it("sends a moved item from its old spot along the belts to its new spot", () => {
    const next = structuredClone(snapshot);
    const item = station(next, "technical::validation").floor_items.pop()!;
    item.item_place = "waiting";
    station(next, "dev::test").floor_items.push(item);
    const nextLayout = layoutFloor(factory, next);
    const plan = reloadTravels(factory, { snapshot, layout }, { snapshot: next, layout: nextLayout });

    const travel = plan.travels.find((each) => each.workItemId === item.work_item_id)!;
    const was = layout.items.find((each) => each.item.work_item_id === item.work_item_id)!;
    const now = nextLayout.items.find((each) => each.item.work_item_id === item.work_item_id)!;
    expect(travel.path[0]).toEqual(was.centre);
    expect(travel.path.at(-1)).toEqual(now.centre);
    expect(travel.leaves).toBe(false);
    expect(travel.durationMs).toBeGreaterThanOrEqual(600);
    expect(plan.appear).toEqual([]);
  });

  it("lets an item moved back up its line simply appear, and an item into the silo leave", () => {
    const next = structuredClone(snapshot);
    const back = station(next, "dev::review").floor_items.pop()!;
    station(next, "dev::doing").floor_items.push(back);
    const released = station(next, "dev::test").floor_items.pop()!;
    next.line_floors[3]!.released_work_item_count += 1;
    const nextLayout = layoutFloor(factory, next);
    const plan = reloadTravels(factory, { snapshot, layout }, { snapshot: next, layout: nextLayout });

    expect(plan.appear).toEqual([back.work_item_id]);
    const leaving = plan.travels.find((each) => each.workItemId === released.work_item_id)!;
    expect(leaving.leaves).toBe(true);
    const silo = nextLayout.silos.find((each) => each.lineKey === "development")!;
    expect(silo.released).toBe(snapshot.line_floors[3]!.released_work_item_count + 1);
  });
});
