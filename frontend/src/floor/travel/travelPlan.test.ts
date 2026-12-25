import { describe, expect, it } from "vitest";
import type { FloorConfiguration } from "../../api/generated/FloorConfiguration";
import type { FloorSnapshot } from "../../api/generated/FloorSnapshot";
import sampleFloorConfiguration from "../layout/fixtures/sampleFloorConfiguration.json";
import sampleFloor from "../layout/fixtures/sampleFloor.json";
import { layoutFloor } from "../layout/floorLayout";
import { arrivalTravels, reloadTravels } from "./travelPlan";

const floorConfiguration = sampleFloorConfiguration as FloorConfiguration;
const floorSnapshot = sampleFloor as FloorSnapshot;
const floorLayout = layoutFloor(floorConfiguration, floorSnapshot);

function station(floorSnapshot: FloorSnapshot, label: string) {
  return floorSnapshot.line_floors.flatMap((line) => line.station_floors).find((candidate) => candidate.step_label === label)!;
}

describe("arrivalTravels", () => {
  describe("the travels of the first load", () => {
    const travels = arrivalTravels(floorLayout);
    const itemLayoutOf = (workItemId: number) => floorLayout.items.find((each) => each.item.work_item_id === workItemId)!;

    it("end at the spot of every item", () => {
      expect(travels).toHaveLength(floorLayout.items.length);
      for (const travel of travels) {
        expect(travel.pathPoints.at(-1)).toEqual(itemLayoutOf(travel.workItemId).centre);
      }
    });

    it("start a short way along the row", () => {
      for (const travel of travels) {
        const itemLayout = itemLayoutOf(travel.workItemId);
        expect(travel.pathPoints[0]!.x).toBeLessThan(itemLayout.centre.x);
        expect(travel.pathPoints[0]!.x).toBeGreaterThan(itemLayout.centre.x - 2.5);
      }
    });

    it("start one after the other", () => {
      const delays = travels.map((travel) => travel.delayMs);
      expect(Math.max(...delays)).toBeGreaterThan(0);
      expect(Math.max(...delays)).toBeLessThanOrEqual(700);
    });
  });
});

describe("reloadTravels", () => {
  describe("an item moved to another line", () => {
    const nextFloorSnapshot = structuredClone(floorSnapshot);
    const floorItem = station(nextFloorSnapshot, "technical::validation").floor_items.pop()!;
    floorItem.item_place = "waiting";
    station(nextFloorSnapshot, "dev::test").floor_items.push(floorItem);
    const nextFloorLayout = layoutFloor(floorConfiguration, nextFloorSnapshot);
    const reloadPlan = reloadTravels(floorConfiguration, { floorSnapshot, floorLayout }, { floorSnapshot: nextFloorSnapshot, floorLayout: nextFloorLayout });
    const travel = reloadPlan.travels.find((each) => each.workItemId === floorItem.work_item_id)!;
    const previousItemLayout = floorLayout.items.find((each) => each.item.work_item_id === floorItem.work_item_id)!;
    const nextItemLayout = nextFloorLayout.items.find((each) => each.item.work_item_id === floorItem.work_item_id)!;

    it("travels from its old spot to its new one", () => {
      expect(travel.pathPoints[0]).toEqual(previousItemLayout.centre);
      expect(travel.pathPoints.at(-1)).toEqual(nextItemLayout.centre);
    });

    it("stays on the floor at the end of its travel", () => {
      expect(travel.leaves).toBe(false);
    });

    it("takes a time long enough to be followed", () => {
      expect(travel.durationMs).toBeGreaterThanOrEqual(600);
    });

    it("does not simply appear", () => {
      expect(reloadPlan.appear).toEqual([]);
    });
  });

  describe("items without a way back along the belts", () => {
    const nextFloorSnapshot = structuredClone(floorSnapshot);
    const returnedFloorItem = station(nextFloorSnapshot, "dev::review").floor_items.pop()!;
    station(nextFloorSnapshot, "dev::doing").floor_items.push(returnedFloorItem);
    const releasedFloorItem = station(nextFloorSnapshot, "dev::test").floor_items.pop()!;
    nextFloorSnapshot.line_floors[3]!.released_work_item_count += 1;
    const nextFloorLayout = layoutFloor(floorConfiguration, nextFloorSnapshot);
    const reloadPlan = reloadTravels(floorConfiguration, { floorSnapshot, floorLayout }, { floorSnapshot: nextFloorSnapshot, floorLayout: nextFloorLayout });

    it("appear in place when they moved back up their line", () => {
      expect(reloadPlan.appear).toEqual([returnedFloorItem.work_item_id]);
    });

    it("leave into the silo when they were released", () => {
      const leavingTravel = reloadPlan.travels.find((each) => each.workItemId === releasedFloorItem.work_item_id)!;
      expect(leavingTravel.leaves).toBe(true);
      const siloLayout = nextFloorLayout.silos.find((each) => each.lineKey === "development")!;
      expect(siloLayout.released).toBe(floorSnapshot.line_floors[3]!.released_work_item_count + 1);
    });
  });
});
