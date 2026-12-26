<script setup lang="ts">
// The selected stray work items: the ones spilled beside a line, the ones in its parked tank, or an ore patch
// (hiding those that do not match the filters). It must not hold the selection; it is given it.
import { type ComputedRef, type EmitFn, computed } from "vue";
import type { FloorConfiguration } from "../api/generated/FloorConfiguration";
import type { FloorSnapshot } from "../api/generated/FloorSnapshot";
import type { Line } from "../api/generated/Line";
import type { OrePatch } from "../api/generated/OrePatch";
import type { OreWorkItem } from "../api/generated/OreWorkItem";
import type { ParkedFloor } from "../api/generated/ParkedFloor";
import type { StrayWorkItem } from "../api/generated/StrayWorkItem";
import { configuredLine } from "../floor/configuredLine";
import { type WorkItemFilters, matchesFilters } from "../floor/dimming";
import { FloorHitKind } from "../floor/layout/FloorHitKind";
import { lineFloorOf } from "../floor/lineFloorOf";
import { noLineReasonSentence } from "./noLineReasonWords";
import { workItemsByProject } from "./workItemsByProject";
import type { StraySelection } from "./selectedStray";
import { lastTouched, oreSentence, oreTitle, parkedSentence, parkedTitle, spillSentence, spillTitle } from "./strayWords";

interface StrayPanelProps {
  floorConfiguration: FloorConfiguration;
  floorSnapshot: FloorSnapshot;
  straySelection: StraySelection;
  workItemFilters: WorkItemFilters;
}
const props: Readonly<StrayPanelProps> = defineProps<StrayPanelProps>();

interface StrayPanelEvents {
  close: [];
}
const emit: EmitFn<StrayPanelEvents> = defineEmits<StrayPanelEvents>();

/** A work item the panel lists; one of the ore says why no line holds it. */
type PanelWorkItem = StrayWorkItem | OreWorkItem;

/** Where the selected work items lie: spilled beside a line, in a parked tank or on an ore patch. */
interface StrayPlace {
  title: string;
  sentence: string;
  strayWorkItems: PanelWorkItem[];
  byProject: boolean;
}

function selectedStrayPlace(): StrayPlace | null {
  const straySelection: StraySelection = props.straySelection;
  if (straySelection.kind === FloorHitKind.Ore) {
    const orePatch: OrePatch | undefined = props.floorSnapshot.ore_patches.find((candidate: OrePatch): boolean => candidate.name === straySelection.name);
    return orePatch ? { title: oreTitle(orePatch.name), sentence: oreSentence(orePatch.work_item_count), strayWorkItems: orePatch.ore_work_items, byProject: true } : null;
  }
  const line: Line | undefined = configuredLine(props.floorConfiguration, straySelection.lineKey);
  if (straySelection.kind === FloorHitKind.Parked) {
    const parkedFloor: ParkedFloor | undefined = lineFloorOf(props.floorSnapshot, straySelection.lineKey)?.parked_tank_floors.find((candidate: ParkedFloor): boolean => candidate.label === straySelection.label);
    return line && parkedFloor
      ? { title: parkedTitle(line.name, parkedFloor.name), sentence: parkedSentence(parkedFloor.stray_work_items.length, parkedFloor.label), strayWorkItems: parkedFloor.stray_work_items, byProject: false }
      : null;
  }
  const spilledStrayWorkItems: StrayWorkItem[] | undefined = lineFloorOf(props.floorSnapshot, straySelection.lineKey)?.spilled_work_items;
  return line && spilledStrayWorkItems
    ? { title: spillTitle(line.name), sentence: spillSentence(spilledStrayWorkItems.length, line.main_label), strayWorkItems: spilledStrayWorkItems, byProject: false }
    : null;
}

/** Work items listed together, under their project when there is one. */
interface StrayWorkItemGroup {
  projectPath: string | null;
  strayWorkItems: PanelWorkItem[];
}

interface ListedStrayWorkItem {
  workItem: PanelWorkItem;
  assigneesText: string;
  lastTouchedText: string;
  /** Null for a work item that a line holds. */
  noLineReasonText: string | null;
}

/** A group as the panel lists it. */
interface ListedStrayWorkItemGroup {
  projectPath: string | null;
  listedWorkItems: ListedStrayWorkItem[];
}

/** What the panel says of the selected place. */
interface StrayDescription {
  title: string;
  sentence: string;
  hiddenWorkItemCount: number;
  groups: ListedStrayWorkItemGroup[];
}

const strayDescription: ComputedRef<StrayDescription | null> = computed((): StrayDescription | null => {
  const strayPlace: StrayPlace | null = selectedStrayPlace();
  if (strayPlace === null) {
    return null;
  }
  const matchingStrayWorkItems: PanelWorkItem[] = strayPlace.strayWorkItems.filter((strayWorkItem: PanelWorkItem): boolean => matchesFilters(strayWorkItem, props.workItemFilters));
  const groups: StrayWorkItemGroup[] = strayPlace.byProject ? workItemsByProject(matchingStrayWorkItems) : [{ projectPath: null, strayWorkItems: matchingStrayWorkItems }];
  return {
    title: strayPlace.title,
    sentence: strayPlace.sentence,
    hiddenWorkItemCount: strayPlace.strayWorkItems.length - matchingStrayWorkItems.length,
    groups: groups.map((group: StrayWorkItemGroup): ListedStrayWorkItemGroup => ({
      projectPath: group.projectPath,
      listedWorkItems: group.strayWorkItems.map((strayWorkItem: PanelWorkItem): ListedStrayWorkItem => ({
        workItem: strayWorkItem,
        assigneesText: strayWorkItem.assignees.length > 0 ? strayWorkItem.assignees.join(", ") : "Unassigned",
        lastTouchedText: lastTouched(strayWorkItem),
        noLineReasonText: "no_line_reason" in strayWorkItem ? noLineReasonSentence(strayWorkItem.no_line_reason) : null,
      })),
    })),
  };
});
</script>

<template>
  <aside v-if="strayDescription" class="panel" aria-label="Work items on no line">
    <header>
      <h2>{{ strayDescription.title }}</h2>
      <button type="button" class="close" aria-label="Close" @click="emit('close')">×</button>
    </header>
    <p class="sentence">{{ strayDescription.sentence }}</p>
    <section v-for="group in strayDescription.groups" :key="group.projectPath ?? ''">
      <h3 v-if="group.projectPath">{{ group.projectPath }} <span class="count">{{ group.listedWorkItems.length }}</span></h3>
      <ul class="work-items">
      <li v-for="listedWorkItem in group.listedWorkItems" :key="listedWorkItem.workItem.work_item_id">
        <div class="first">
          <span class="iid">#{{ listedWorkItem.workItem.iid }}</span>
          <a :href="listedWorkItem.workItem.web_url" target="_blank" rel="noopener">{{ listedWorkItem.workItem.title }}</a>
        </div>
        <div class="facts">
          <span v-if="!group.projectPath">{{ listedWorkItem.workItem.project_path }}</span>
          <span>{{ listedWorkItem.assigneesText }}</span>
          <span>{{ listedWorkItem.lastTouchedText }}</span>
        </div>
        <p v-if="listedWorkItem.noLineReasonText" class="no-line-reason">{{ listedWorkItem.noLineReasonText }}</p>
        <div v-if="listedWorkItem.workItem.labels.length > 0" class="chips">
          <span v-for="label in listedWorkItem.workItem.labels" :key="label" class="chip">{{ label }}</span>
        </div>
      </li>
      </ul>
    </section>
    <p v-if="strayDescription.hiddenWorkItemCount > 0" class="hidden">
      {{ strayDescription.hiddenWorkItemCount }} more {{ strayDescription.hiddenWorkItemCount === 1 ? "does" : "do" }} not match the filters.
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

h2 {
  flex: 1;
  margin: 0;
  font-size: 17px;
  font-weight: 600;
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

h3 {
  margin: 8px 0 4px;
  font-size: 14px;
  font-weight: 600;
  overflow-wrap: anywhere;
}

.count {
  margin-left: 6px;
  font-weight: 400;
  color: var(--muted);
}

.sentence {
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

.no-line-reason {
  margin: 0;
  font-size: 12px;
  line-height: 1.4;
  color: var(--text-soft);
  overflow-wrap: anywhere;
}

.hidden {
  margin: 0;
  font-size: 12px;
  color: var(--muted);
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
</style>
