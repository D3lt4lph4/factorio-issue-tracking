import { describe, expect, it } from "vitest";
import type { FloorConfiguration } from "../../api/generated/FloorConfiguration";
import type { FloorSnapshot } from "../../api/generated/FloorSnapshot";
import type { FloorWorkItem } from "../../api/generated/FloorWorkItem";
import type { StationFloor } from "../../api/generated/StationFloor";
import { WorkItemPlace } from "../../api/servedList/WorkItemPlace";
import sampleFloorConfiguration from "../layout/fixtures/sampleFloorConfiguration.json";
import sampleFloor from "../layout/fixtures/sampleFloor.json";
import { type FloorLayout, layoutFloor } from "../layout/floorLayout";
import type { SiloLayout, WorkItemLayout } from "../layout/line/lineLayout";
import { type ReloadPlan, type Travel, arrivalTravels, reloadTravels } from "./travelPlan";

const floorConfiguration: FloorConfiguration = sampleFloorConfiguration as FloorConfiguration;
const floorSnapshot: FloorSnapshot = sampleFloor as FloorSnapshot;
const floorLayout: FloorLayout = layoutFloor(floorConfiguration, floorSnapshot);

function station(floorSnapshot: FloorSnapshot, label: string): StationFloor {
  return floorSnapshot.line_floors.flatMap((line) => line.station_floors).find((candidate) => candidate.step_label === label)!;
}

describe("arrivalTravels", () => {
  describe("the travels of the first load", () => {
    const travels: Travel[] = arrivalTravels(floorLayout);
    const workItemLayoutOf = (workItemId: number): WorkItemLayout => floorLayout.workItems.find((each) => each.workItem.work_item_id === workItemId)!;

    it("end at the spot of every work item", () => {
      expect(travels).toHaveLength(floorLayout.workItems.length);
      for (const travel of travels) {
        expect(travel.pathPoints.at(-1)).toEqual(workItemLayoutOf(travel.workItemId).centre);
      }
    });

    it("start a short way along the row", () => {
      for (const travel of travels) {
        const workItemLayout: WorkItemLayout = workItemLayoutOf(travel.workItemId);
        expect(travel.pathPoints[0]!.x).toBeLessThan(workItemLayout.centre.x);
        expect(travel.pathPoints[0]!.x).toBeGreaterThan(workItemLayout.centre.x - 2.5);
      }
    });

    it("start one after the other", () => {
      const delays: number[] = travels.map((travel) => travel.delayMs);
      expect(Math.max(...delays)).toBeGreaterThan(0);
      expect(Math.max(...delays)).toBeLessThanOrEqual(700);
    });
  });
});

describe("reloadTravels", () => {
  describe("a work item moved to another line", () => {
    const nextFloorSnapshot: FloorSnapshot = structuredClone(floorSnapshot);
    const floorWorkItem: FloorWorkItem = station(nextFloorSnapshot, "technical::validation").floor_work_items.pop()!;
    floorWorkItem.work_item_place = WorkItemPlace.Waiting;
    station(nextFloorSnapshot, "dev::test").floor_work_items.push(floorWorkItem);
    const nextFloorLayout: FloorLayout = layoutFloor(floorConfiguration, nextFloorSnapshot);
    const reloadPlan: ReloadPlan = reloadTravels(floorConfiguration, { floorSnapshot, floorLayout }, { floorSnapshot: nextFloorSnapshot, floorLayout: nextFloorLayout });
    const travel: Travel = reloadPlan.travels.find((each) => each.workItemId === floorWorkItem.work_item_id)!;
    const previousWorkItemLayout: WorkItemLayout = floorLayout.workItems.find((each) => each.workItem.work_item_id === floorWorkItem.work_item_id)!;
    const nextWorkItemLayout: WorkItemLayout = nextFloorLayout.workItems.find((each) => each.workItem.work_item_id === floorWorkItem.work_item_id)!;

    it("travels from its old spot to its new one", () => {
      expect(travel.pathPoints[0]).toEqual(previousWorkItemLayout.centre);
      expect(travel.pathPoints.at(-1)).toEqual(nextWorkItemLayout.centre);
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

  describe("work items without a way back along the belts", () => {
    const nextFloorSnapshot: FloorSnapshot = structuredClone(floorSnapshot);
    const returnedFloorWorkItem: FloorWorkItem = station(nextFloorSnapshot, "dev::review").floor_work_items.pop()!;
    station(nextFloorSnapshot, "dev::doing").floor_work_items.push(returnedFloorWorkItem);
    const releasedFloorWorkItem: FloorWorkItem = station(nextFloorSnapshot, "dev::test").floor_work_items.pop()!;
    nextFloorSnapshot.line_floors[3]!.released_work_item_count += 1;
    const nextFloorLayout: FloorLayout = layoutFloor(floorConfiguration, nextFloorSnapshot);
    const reloadPlan: ReloadPlan = reloadTravels(floorConfiguration, { floorSnapshot, floorLayout }, { floorSnapshot: nextFloorSnapshot, floorLayout: nextFloorLayout });

    it("appear in place when they moved back up their line", () => {
      expect(reloadPlan.appear).toEqual([returnedFloorWorkItem.work_item_id]);
    });

    it("leave into the silo when they were released", () => {
      const leavingTravel: Travel = reloadPlan.travels.find((each) => each.workItemId === releasedFloorWorkItem.work_item_id)!;
      expect(leavingTravel.leaves).toBe(true);
      const siloLayout: SiloLayout = nextFloorLayout.silos.find((each) => each.lineKey === "development")!;
      expect(siloLayout.released).toBe(floorSnapshot.line_floors[3]!.released_work_item_count + 1);
    });
  });
});
