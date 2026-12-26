<script setup lang="ts">
// The selected station: its line and step, scoped label, why it is in its state, and its work items (hiding those that do not match the filters).
// It must not hold the selection or the filters; it is given them.
import { type ComputedRef, type EmitFn, type Ref, computed, nextTick, ref, watch } from "vue";
import type { FloorConfiguration } from "../api/generated/FloorConfiguration";
import type { FloorWorkItem } from "../api/generated/FloorWorkItem";
import type { FloorSnapshot } from "../api/generated/FloorSnapshot";
import type { Line } from "../api/generated/Line";
import type { StationFloor } from "../api/generated/StationFloor";
import type { Step } from "../api/generated/Step";
import type { StorageFloor } from "../api/generated/StorageFloor";
import { WorkItemDeadlineStatus } from "../api/servedList/WorkItemDeadlineStatus";
import { WorkItemPlace } from "../api/servedList/WorkItemPlace";
import { configuredLine } from "../floor/configuredLine";
import { type WorkItemFilters, matchesFilters } from "../floor/dimming";
import { lineFloorOf } from "../floor/lineFloorOf";
import type { StationSelection } from "./selectedStation";
import { stationExplanation } from "./stationExplanation";
import { warningWords } from "./warningWords";
import type { FeatureProgress } from "../api/generated/FeatureProgress";

interface StationPanelProps {
  floorConfiguration: FloorConfiguration;
  floorSnapshot: FloorSnapshot;
  stationSelection: StationSelection;
  workItemFilters: WorkItemFilters;
}
const props: Readonly<StationPanelProps> = defineProps<StationPanelProps>();

interface StationPanelEvents {
  close: [];
}
const emit: EmitFn<StationPanelEvents> = defineEmits<StationPanelEvents>();

const DEADLINE_STATUS_WORDS: Record<WorkItemDeadlineStatus, string> = {
  [WorkItemDeadlineStatus.Late]: "Late",
  [WorkItemDeadlineStatus.AtRisk]: "At risk",
  [WorkItemDeadlineStatus.OnTrack]: "On track",
  [WorkItemDeadlineStatus.NoDeadline]: "No deadline",
};

function daysText(dayCount: number): string {
  return `${Math.round(dayCount * 10) / 10}`;
}

const featureTitles: ComputedRef<Map<number, string>> = computed((): Map<number, string> => new Map(props.floorSnapshot.feature_progresses.map((featureProgress: FeatureProgress): [number, string] => [featureProgress.feature_id, featureProgress.title])));

/** The storage of the line for its first station; null for the others, and for a line without storage. */
function storageBeforeStation(line: Line, step: Step): StorageFloor | null {
  if (line.steps[0]?.label !== step.label) {
    return null;
  }
  return lineFloorOf(props.floorSnapshot, line.key)?.storage_floor ?? null;
}

/** A work item at the station, as the panel lists it. */
interface ListedFloorWorkItem {
  workItem: FloorWorkItem;
  assigneesText: string;
  workItemPlaceText: string;
  ageText: string;
  deadlineStatusText: string;
  featureTitles: string[];
  warnings: string[];
}

/** What the panel says of the selected station. */
interface StationDescription {
  title: string;
  label: string;
  explanation: string;
  listedWorkItems: ListedFloorWorkItem[];
  hiddenWorkItemCount: number;
}

const stationDescription: ComputedRef<StationDescription | null> = computed((): StationDescription | null => {
  const line: Line | undefined = configuredLine(props.floorConfiguration, props.stationSelection.lineKey);
  const step: Step | undefined = line?.steps.find((candidate: Step): boolean => candidate.label === props.stationSelection.stepLabel);
  const stationFloor: StationFloor | undefined = lineFloorOf(props.floorSnapshot, props.stationSelection.lineKey)?.station_floors.find(
    (candidate: StationFloor): boolean => candidate.step_label === props.stationSelection.stepLabel,
  );
  if (!line || !step || !stationFloor) {
    return null;
  }
  const listedWorkItems: ListedFloorWorkItem[] = stationFloor.floor_work_items
    .filter((floorWorkItem: FloorWorkItem): boolean => matchesFilters(floorWorkItem, props.workItemFilters))
    .map((floorWorkItem: FloorWorkItem): ListedFloorWorkItem => ({
      workItem: floorWorkItem,
      assigneesText: floorWorkItem.assignees.length > 0 ? floorWorkItem.assignees.join(", ") : "Unassigned",
      workItemPlaceText: floorWorkItem.work_item_place === WorkItemPlace.InWork ? "In work" : "Waiting",
      ageText: `${daysText(floorWorkItem.days_in_step)} d of ${daysText(floorWorkItem.expected_days)} d`,
      deadlineStatusText: DEADLINE_STATUS_WORDS[floorWorkItem.work_item_deadline_status],
      featureTitles: floorWorkItem.feature_ids.length > 0 ? floorWorkItem.feature_ids.map((id: number): string => featureTitles.value.get(id) ?? `Feature ${id}`) : ["No feature"],
      warnings: floorWorkItem.work_item_warnings.map(warningWords),
    }));
  return {
    title: `${line.name} · ${step.name}`,
    label: step.label,
    explanation: stationExplanation(props.floorConfiguration, {
      lineKey: line.key,
      step,
      stationFloor,
      storageFloor: storageBeforeStation(line, step),
    }),
    listedWorkItems,
    hiddenWorkItemCount: stationFloor.floor_work_items.length - listedWorkItems.length,
  };
});

const list: Ref<HTMLElement | null> = ref(null);
watch(
  (): number | null => props.stationSelection.workItemId,
  async (id: number | null): Promise<void> => {
    if (id === null) {
      return;
    }
    await nextTick();
    list.value?.querySelector(`[data-work-item="${id}"]`)?.scrollIntoView({ block: "nearest" });
  },
  { immediate: true },
);
</script>

<template>
  <aside v-if="stationDescription" class="panel" aria-label="Station">
    <header>
      <div class="heading">
        <h2>{{ stationDescription.title }}</h2>
        <code>{{ stationDescription.label }}</code>
      </div>
      <button type="button" class="close" aria-label="Close" @click="emit('close')">×</button>
    </header>
    <p class="explanation">{{ stationDescription.explanation }}</p>
    <ul ref="list" class="work-items">
      <li
        v-for="listedWorkItem in stationDescription.listedWorkItems"
        :key="listedWorkItem.workItem.work_item_id"
        :data-work-item="listedWorkItem.workItem.work_item_id"
        :class="{ highlighted: listedWorkItem.workItem.work_item_id === stationSelection.workItemId }"
      >
        <div class="first">
          <span class="iid">#{{ listedWorkItem.workItem.iid }}</span>
          <a :href="listedWorkItem.workItem.web_url" target="_blank" rel="noopener">{{ listedWorkItem.workItem.title }}</a>
        </div>
        <div class="facts">
          <span>{{ listedWorkItem.assigneesText }}</span>
          <span>{{ listedWorkItem.workItemPlaceText }}</span>
          <span :class="`tone-${listedWorkItem.workItem.age_tone}`">{{ listedWorkItem.ageText }}</span>
          <span :class="`deadline-${listedWorkItem.workItem.work_item_deadline_status}`">{{ listedWorkItem.deadlineStatusText }}</span>
        </div>
        <div class="chips">
          <span v-for="featureTitle in listedWorkItem.featureTitles" :key="featureTitle" class="chip">{{ featureTitle }}</span>
          <a
            v-for="mergeRequest in listedWorkItem.workItem.work_item_merge_requests"
            :key="mergeRequest.web_url"
            class="chip"
            :class="{ problem: mergeRequest.reviewers.length === 0 }"
            :href="mergeRequest.web_url"
            target="_blank"
            rel="noopener"
          >
            {{ mergeRequest.repository }}:
            {{ mergeRequest.reviewers.length > 0 ? `review by ${mergeRequest.reviewers.join(", ")}` : "no reviewer" }}
          </a>
        </div>
        <ul v-if="listedWorkItem.warnings.length > 0" class="warnings">
          <li v-for="warning in listedWorkItem.warnings" :key="warning">{{ warning }}</li>
        </ul>
      </li>
    </ul>
    <p v-if="stationDescription.hiddenWorkItemCount > 0" class="hidden">
      {{ stationDescription.hiddenWorkItemCount }} more {{ stationDescription.hiddenWorkItemCount === 1 ? "does" : "do" }} not match the filters.
    </p>
  </aside>
</template>

<style scoped>
.panel {
  display: flex;
  flex-direction: column;
  gap: 10px;
  min-height: 0;
  overflow-y: auto;
  padding: 14px 16px;
  background: var(--surface);
  border-left: 1px solid var(--border);
}

header {
  display: flex;
  align-items: flex-start;
  gap: 8px;
}

.heading {
  flex: 1;
  display: flex;
  flex-wrap: wrap;
  align-items: baseline;
  gap: 2px 10px;
}

h2 {
  margin: 0;
  font-size: 17px;
  font-weight: 600;
}

code {
  font-size: 12px;
  color: var(--muted);
}

.close {
  flex: none;
  width: 40px;
  height: 40px;
  margin: -8px -8px 0 0;
  border: none;
  border-radius: 8px;
  background: transparent;
  color: var(--text);
  font-size: 24px;
  cursor: pointer;
}

.explanation {
  margin: 0;
  font-size: 14px;
  line-height: 1.45;
  color: var(--text-soft);
}

.work-items {
  margin: 0;
  padding: 0;
  list-style: none;
}

.work-items > li {
  display: flex;
  flex-direction: column;
  gap: 5px;
  padding: 9px 6px;
  border-top: 1px solid var(--border);
  font-size: 14px;
}

.work-items > li.highlighted {
  background: #1d3440;
  box-shadow: inset 3px 0 0 var(--selection);
}

.first {
  display: flex;
  gap: 8px;
  align-items: baseline;
}

.iid {
  flex: none;
  font-family: ui-monospace, monospace;
  font-size: 12px;
  color: var(--muted);
}

a {
  color: var(--text);
}

.first a {
  font-weight: 500;
}

.facts {
  display: flex;
  flex-wrap: wrap;
  gap: 2px 12px;
  font-size: 12px;
  color: var(--muted);
  font-variant-numeric: tabular-nums;
}

.tone-within {
  color: #93cff2;
}

.tone-up_to_twice {
  color: #f0a33a;
  font-weight: 600;
}

.tone-beyond {
  color: #ff8a7a;
  font-weight: 600;
}

.deadline-late {
  color: #ff8a7a;
  font-weight: 600;
}

.deadline-at_risk {
  color: #f0a33a;
  font-weight: 600;
}

.chips {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
  font-size: 12px;
}

.chip {
  padding: 2px 8px;
  border-radius: 999px;
  background: #2b3038;
  color: var(--text-soft);
  text-decoration: none;
}

a.chip {
  background: #1f3347;
  color: #a9d4f5;
}

a.chip.problem {
  background: #4a1f1a;
  color: #ffb3a6;
}

.warnings {
  margin: 0;
  padding-left: 18px;
  font-size: 12px;
  color: #ffcf70;
}

.hidden {
  margin: 0;
  font-size: 12px;
  color: var(--muted);
}
</style>
