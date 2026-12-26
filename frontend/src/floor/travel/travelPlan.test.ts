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
import type { LineFloor } from "../../api/generated/LineFloor";

const floorConfiguration: FloorConfiguration = sampleFloorConfiguration as FloorConfiguration;
const floorSnapshot: FloorSnapshot = sampleFloor as FloorSnapshot;
const floorLayout: FloorLayout = layoutFloor(floorConfiguration, floorSnapshot);

function station(floorSnapshot: FloorSnapshot, label: string): StationFloor {
  return floorSnapshot.line_floors.flatMap((line: LineFloor): StationFloor[] => line.station_floors).find((candidate: StationFloor): boolean => candidate.step_label === label)!;
}

const LONGEST_ARRIVAL_TILES: number = 2.5;
const LATEST_START_MS: number = 700;
const DEVELOPMENT_LINE_INDEX: number = 3;

describe("arrivalTravels", (): void => {
  describe("the travels of the first load", (): void => {
    const travels: Travel[] = arrivalTravels(floorLayout);
    const workItemLayoutOf = (workItemId: number): WorkItemLayout => floorLayout.workItems.find((each: WorkItemLayout): boolean => each.workItem.work_item_id === workItemId)!;

    it("are one per work item, each ending at its spot", (): void => {
      expect(travels).toHaveLength(floorLayout.workItems.length);
      for (const travel of travels) {
        expect(travel.pathPoints.at(-1)).toEqual(workItemLayoutOf(travel.workItemId).centre);
      }
    });

    it("start a short way along the row", (): void => {
      for (const travel of travels) {
        const workItemLayout: WorkItemLayout = workItemLayoutOf(travel.workItemId);
        expect(travel.pathPoints[0]!.x).toBeLessThan(workItemLayout.centre.x);
        expect(travel.pathPoints[0]!.x).toBeGreaterThan(workItemLayout.centre.x - LONGEST_ARRIVAL_TILES);
      }
    });

    it("start one after the other", (): void => {
      const delays: number[] = travels.map((travel: Travel): number => travel.delayMs);
      expect(Math.max(...delays)).toBeGreaterThan(0);
      expect(Math.max(...delays)).toBeLessThanOrEqual(LATEST_START_MS);
    });
  });
});

describe("reloadTravels", (): void => {
  describe("a work item moved to another line", (): void => {
    const nextFloorSnapshot: FloorSnapshot = structuredClone(floorSnapshot);
    const floorWorkItem: FloorWorkItem = station(nextFloorSnapshot, "technical::validation").floor_work_items.pop()!;
    floorWorkItem.work_item_place = WorkItemPlace.Waiting;
    station(nextFloorSnapshot, "dev::test").floor_work_items.push(floorWorkItem);
    const nextFloorLayout: FloorLayout = layoutFloor(floorConfiguration, nextFloorSnapshot);
    const reloadPlan: ReloadPlan = reloadTravels(floorConfiguration, { floorSnapshot, floorLayout }, { floorSnapshot: nextFloorSnapshot, floorLayout: nextFloorLayout });
    const travel: Travel = reloadPlan.travels.find((each: Travel): boolean => each.workItemId === floorWorkItem.work_item_id)!;
    const previousWorkItemLayout: WorkItemLayout = floorLayout.workItems.find((each: WorkItemLayout): boolean => each.workItem.work_item_id === floorWorkItem.work_item_id)!;
    const nextWorkItemLayout: WorkItemLayout = nextFloorLayout.workItems.find((each: WorkItemLayout): boolean => each.workItem.work_item_id === floorWorkItem.work_item_id)!;

    it("travels from its old spot to its new one", (): void => {
      expect(travel.pathPoints[0]).toEqual(previousWorkItemLayout.centre);
      expect(travel.pathPoints.at(-1)).toEqual(nextWorkItemLayout.centre);
    });

    it("stays on the floor at the end of its travel", (): void => {
      expect(travel.leaves).toBe(false);
    });

    it("takes a time long enough to be followed", (): void => {
      const SHORTEST_FOLLOWABLE_MS: number = 600;
      expect(travel.durationMs).toBeGreaterThanOrEqual(SHORTEST_FOLLOWABLE_MS);
    });

    it("does not simply appear", (): void => {
      expect(reloadPlan.appearingWorkItemIds).toEqual([]);
    });
  });

  describe("work items without a way back along the belts", (): void => {
    const nextFloorSnapshot: FloorSnapshot = structuredClone(floorSnapshot);
    const returnedFloorWorkItem: FloorWorkItem = station(nextFloorSnapshot, "dev::review").floor_work_items.pop()!;
    station(nextFloorSnapshot, "dev::doing").floor_work_items.push(returnedFloorWorkItem);
    const releasedFloorWorkItem: FloorWorkItem = station(nextFloorSnapshot, "dev::test").floor_work_items.pop()!;
    nextFloorSnapshot.line_floors[DEVELOPMENT_LINE_INDEX]!.released_work_item_count += 1;
    const nextFloorLayout: FloorLayout = layoutFloor(floorConfiguration, nextFloorSnapshot);
    const reloadPlan: ReloadPlan = reloadTravels(floorConfiguration, { floorSnapshot, floorLayout }, { floorSnapshot: nextFloorSnapshot, floorLayout: nextFloorLayout });

    it("appear in place when they moved back up their line", (): void => {
      expect(reloadPlan.appearingWorkItemIds).toEqual([returnedFloorWorkItem.work_item_id]);
    });

    it("leave the floor in a travel when they were released", (): void => {
      const leavingTravel: Travel = reloadPlan.travels.find((each: Travel): boolean => each.workItemId === releasedFloorWorkItem.work_item_id)!;
      expect(leavingTravel.leaves).toBe(true);
    });

    it("are counted by the silo of their line in the new layout when they were released", (): void => {
      const siloLayout: SiloLayout = nextFloorLayout.silos.find((each: SiloLayout): boolean => each.lineKey === "development")!;
      expect(siloLayout.releasedWorkItemCount).toBe(floorSnapshot.line_floors[DEVELOPMENT_LINE_INDEX]!.released_work_item_count + 1);
    });
  });
});
