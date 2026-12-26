// Floors made from another by changing what its parts say about themselves, to draw the looks the recorded floors do not have.
import type { Factory } from "../../../api/generated/Factory";
import type { Line } from "../../../api/generated/Line";
import type { LineFloor } from "../../../api/generated/LineFloor";
import { AgeTone } from "../../../api/servedList/AgeTone";
import type { StationState } from "../../../api/servedList/StationState";
import { StepRequirement } from "../../../api/servedList/StepRequirement";
import { WorkItemWarningKind } from "../../../api/servedList/WorkItemWarningKind";
import type { FloorConfigurationWithSnapshot } from "../../layout/fixtures/madeUpFloor";
import type { StationFloor } from "../../../api/generated/StationFloor";
import type { FloorWorkItem } from "../../../api/generated/FloorWorkItem";
import type { Step } from "../../../api/generated/Step";
import type { StrayWorkItem } from "../../../api/generated/StrayWorkItem";

const AGE_TONES: AgeTone[] = [AgeTone.Within, AgeTone.UpToTwice, AgeTone.Beyond];
/** Wider than the room any part of the floor has for a count. */
const WIDE_WORK_ITEM_COUNT: number = 1234567;
const WIDE_NAME: string = "A name much wider than the part of the floor it is written on";

function withLineFloors({ floorConfiguration, floorSnapshot }: FloorConfigurationWithSnapshot, changedLineFloor: (lineFloor: LineFloor) => LineFloor): FloorConfigurationWithSnapshot {
  return { floorConfiguration, floorSnapshot: { ...floorSnapshot, line_floors: floorSnapshot.line_floors.map(changedLineFloor) } };
}

export function withEveryStationIn(stationState: StationState, floor: FloorConfigurationWithSnapshot): FloorConfigurationWithSnapshot {
  return withLineFloors(floor, (lineFloor: LineFloor): LineFloor => ({
    ...lineFloor,
    station_floors: lineFloor.station_floors.map((stationFloor: StationFloor): StationFloor => ({ ...stationFloor, station_state: stationState })),
  }));
}

/** Every factory, line, group and step has a wide name; the steps have items lacking a requirement; the items take the three age tones in turn, every second one with a warning. */
export function withTroubledStations(floor: FloorConfigurationWithSnapshot): FloorConfigurationWithSnapshot {
  const { floorConfiguration, floorSnapshot }: FloorConfigurationWithSnapshot = withLineFloors(floor, (lineFloor: LineFloor): LineFloor => ({
    ...lineFloor,
    station_floors: lineFloor.station_floors.map((stationFloor: StationFloor): StationFloor => ({
      ...stationFloor,
      work_item_count_lacking_requirement: 2,
      floor_work_items: stationFloor.floor_work_items.map((floorWorkItem: FloorWorkItem, index: number): FloorWorkItem => ({
        ...floorWorkItem,
        age_tone: AGE_TONES[index % AGE_TONES.length]!,
        days_in_step: 12,
        work_item_warnings: index % 2 === 0 ? [{ kind: WorkItemWarningKind.NoMergeRequest }] : [],
      })),
    })),
  }));
  const lines: Line[] = floorConfiguration.lines.map((line: Line): Line => ({
    ...line,
    name: WIDE_NAME,
    factory_name: wideFactoryName(line.factory_name),
    group: line.group && `${WIDE_NAME} ${line.group}`,
    steps: line.steps.map((step: Step): Step => ({ ...step, name: WIDE_NAME, requires: [StepRequirement.Reviewer] })),
  }));
  const factories: Factory[] = floorConfiguration.factories.map((factory: Factory): Factory => ({ ...factory, name: wideFactoryName(factory.name) }));
  const ore_factory_name: string | null = floorConfiguration.ore_factory_name && wideFactoryName(floorConfiguration.ore_factory_name);
  return { floorConfiguration: { ...floorConfiguration, factories, lines, ore_factory_name }, floorSnapshot };
}

/** Factories keep different names: it is what tells them apart. */
function wideFactoryName(factoryName: string): string {
  return `${WIDE_NAME} ${factoryName}`;
}

/** Rockets and trains being loaded carry a wide count of work items; where none was being loaded one now carries a single work item. */
export function withWideCounts(floor: FloorConfigurationWithSnapshot): FloorConfigurationWithSnapshot {
  return withLineFloors(floor, (lineFloor: LineFloor): LineFloor => ({
    ...lineFloor,
    released_work_item_count: WIDE_WORK_ITEM_COUNT,
    silo: {
      ...lineFloor.silo,
      loading_rocket: lineFloor.silo.loading_rocket
        ? { ...lineFloor.silo.loading_rocket, work_item_count: WIDE_WORK_ITEM_COUNT }
        : { title: "", start_date: "2026-11-22", due_date: "2026-12-19", work_item_count: 1 },
    },
    storage_floor: lineFloor.storage_floor && { ...lineFloor.storage_floor, work_item_count: WIDE_WORK_ITEM_COUNT },
  }));
}

export function withEmptyStorages(floor: FloorConfigurationWithSnapshot): FloorConfigurationWithSnapshot {
  return withLineFloors(floor, (lineFloor: LineFloor): LineFloor => ({
    ...lineFloor,
    storage_floor: lineFloor.storage_floor && { ...lineFloor.storage_floor, work_item_count: 0, is_overflowing: false, stored_work_items: [] },
  }));
}

/** More work items are spilled beside every line that had some than a spill draws. */
export function withLargeSpills(floor: FloorConfigurationWithSnapshot): FloorConfigurationWithSnapshot {
  return withLineFloors(floor, (lineFloor: LineFloor): LineFloor => ({ ...lineFloor, spilled_work_items: lineFloor.spilled_work_items.flatMap((strayWorkItem: StrayWorkItem): StrayWorkItem[] => Array.from({ length: 6 }, (): StrayWorkItem => strayWorkItem)) }));
}

/** The floor with none of its lines but one, and only the factory that line stands in. */
export function withOnlyLine(lineKey: string, { floorConfiguration, floorSnapshot }: FloorConfigurationWithSnapshot): FloorConfigurationWithSnapshot {
  const lines: Line[] = floorConfiguration.lines.filter((line: Line): boolean => line.key === lineKey);
  const factories: Factory[] = floorConfiguration.factories.filter((factory: Factory): boolean => lines.some((line: Line): boolean => line.factory_name === factory.name));
  return {
    floorConfiguration: { ...floorConfiguration, factories, lines },
    floorSnapshot: { ...floorSnapshot, line_floors: floorSnapshot.line_floors.filter((lineFloor: LineFloor): boolean => lineFloor.key === lineKey) },
  };
}
