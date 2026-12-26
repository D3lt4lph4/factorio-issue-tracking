<script setup lang="ts">
// The selected storage: its line and name, scoped label, how full it is, and its work items in the order they should be started
// (hiding those that do not match the filters). It must not hold the selection or the filters; it is given them.
import { type ComputedRef, type EmitFn, computed } from "vue";
import type { FloorConfiguration } from "../api/generated/FloorConfiguration";
import type { FloorSnapshot } from "../api/generated/FloorSnapshot";
import type { Line } from "../api/generated/Line";
import type { StorageFloor } from "../api/generated/StorageFloor";
import type { StoredWorkItem } from "../api/generated/StoredWorkItem";
import { configuredLine } from "../floor/configuredLine";
import { type WorkItemFilters, matchesFilters } from "../floor/dimming";
import { lineFloorOf } from "../floor/lineFloorOf";
import { warningWords } from "../station/warningWords";
import type { StorageSelection } from "./selectedStorage";
import type { FeatureProgress } from "../api/generated/FeatureProgress";

interface StoragePanelProps {
  floorConfiguration: FloorConfiguration;
  floorSnapshot: FloorSnapshot;
  storageSelection: StorageSelection;
  workItemFilters: WorkItemFilters;
}
const props: Readonly<StoragePanelProps> = defineProps<StoragePanelProps>();

interface StoragePanelEvents {
  close: [];
}
const emit: EmitFn<StoragePanelEvents> = defineEmits<StoragePanelEvents>();

function storageSentence(storageFloor: StorageFloor): string {
  if (storageFloor.work_item_count === 0) {
    return "Nothing waits here.";
  }
  if (storageFloor.capacity === null) {
    return `${storageFloor.work_item_count} not started, highest priority first.`;
  }
  if (storageFloor.is_overflowing) {
    return `${storageFloor.work_item_count} not started: ${storageFloor.work_item_count - storageFloor.capacity} over its capacity of ${storageFloor.capacity}. Highest priority first.`;
  }
  return `${storageFloor.work_item_count} not started, out of a capacity of ${storageFloor.capacity}. Highest priority first.`;
}

const featureTitles: ComputedRef<Map<number, string>> = computed((): Map<number, string> => new Map(props.floorSnapshot.feature_progresses.map((featureProgress: FeatureProgress): [number, string] => [featureProgress.feature_id, featureProgress.title])));

/** A work item in the storage, as the panel lists it. */
interface ListedStoredWorkItem {
  workItem: StoredWorkItem;
  priorityText: string;
  assigneesText: string;
  ageText: string;
  featureTitles: string[];
  warnings: string[];
}

/** What the panel says of the selected storage. */
interface StorageDescription {
  title: string;
  label: string;
  sentence: string;
  isOverflowing: boolean;
  listedWorkItems: ListedStoredWorkItem[];
  hiddenWorkItemCount: number;
}

const storageDescription: ComputedRef<StorageDescription | null> = computed((): StorageDescription | null => {
  const line: Line | undefined = configuredLine(props.floorConfiguration, props.storageSelection.lineKey);
  const storageFloor: StorageFloor | null | undefined = lineFloorOf(props.floorSnapshot, props.storageSelection.lineKey)?.storage_floor;
  if (!line || !storageFloor) {
    return null;
  }
  const listedWorkItems: ListedStoredWorkItem[] = storageFloor.stored_work_items
    .filter((storedWorkItem: StoredWorkItem): boolean => matchesFilters(storedWorkItem, props.workItemFilters))
    .map((storedWorkItem: StoredWorkItem): ListedStoredWorkItem => ({
      workItem: storedWorkItem,
      priorityText: storedWorkItem.priority === null ? "No priority" : `Priority ${storedWorkItem.priority}`,
      assigneesText: storedWorkItem.assignees.length > 0 ? storedWorkItem.assignees.join(", ") : "Unassigned",
      ageText: `Stored ${Math.round(storedWorkItem.days_in_storage)} d`,
      featureTitles: storedWorkItem.feature_ids.length > 0 ? storedWorkItem.feature_ids.map((id: number): string => featureTitles.value.get(id) ?? `Feature ${id}`) : ["No feature"],
      warnings: storedWorkItem.work_item_warnings.map(warningWords),
    }));
  return {
    title: `${line.name} · ${storageFloor.name}`,
    label: storageFloor.label,
    sentence: storageSentence(storageFloor),
    isOverflowing: storageFloor.is_overflowing,
    listedWorkItems,
    hiddenWorkItemCount: storageFloor.stored_work_items.length - listedWorkItems.length,
  };
});
</script>

<template>
  <aside v-if="storageDescription" class="panel" aria-label="Storage">
    <header>
      <div class="heading">
        <h2>{{ storageDescription.title }}</h2>
        <code>{{ storageDescription.label }}</code>
      </div>
      <button type="button" class="close" aria-label="Close" @click="emit('close')">×</button>
    </header>
    <p class="fill" :class="{ overflowing: storageDescription.isOverflowing }">{{ storageDescription.sentence }}</p>
    <ul class="work-items">
      <li v-for="listedWorkItem in storageDescription.listedWorkItems" :key="listedWorkItem.workItem.work_item_id">
        <div class="first">
          <span class="iid">#{{ listedWorkItem.workItem.iid }}</span>
          <a :href="listedWorkItem.workItem.web_url" target="_blank" rel="noopener">{{ listedWorkItem.workItem.title }}</a>
        </div>
        <div class="facts">
          <span :class="{ prioritised: listedWorkItem.workItem.priority !== null }">{{ listedWorkItem.priorityText }}</span>
          <span>{{ listedWorkItem.assigneesText }}</span>
          <span>{{ listedWorkItem.ageText }}</span>
        </div>
        <div class="chips">
          <span v-for="featureTitle in listedWorkItem.featureTitles" :key="featureTitle" class="chip">{{ featureTitle }}</span>
        </div>
        <ul v-if="listedWorkItem.warnings.length > 0" class="warnings">
          <li v-for="warning in listedWorkItem.warnings" :key="warning">{{ warning }}</li>
        </ul>
      </li>
    </ul>
    <p v-if="storageDescription.hiddenWorkItemCount > 0" class="hidden">
      {{ storageDescription.hiddenWorkItemCount }} more {{ storageDescription.hiddenWorkItemCount === 1 ? "does" : "do" }} not match the filters.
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

.fill {
  margin: 0;
  font-size: 14px;
  line-height: 1.45;
  color: var(--text-soft);
}

.fill.overflowing {
  color: #ffb08a;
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

.prioritised {
  color: #7fd3df;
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
