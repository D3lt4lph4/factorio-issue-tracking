<script setup lang="ts">
// The selected station: its line and step, scoped label, why it is in its state, and its work items (hiding those that do not match the filters).
// It must not hold the selection or the filters; it is given them.
import { computed, nextTick, ref, watch } from "vue";
import type { Factory } from "../api/generated/Factory";
import type { FloorItem } from "../api/generated/FloorItem";
import type { FloorSnapshot } from "../api/generated/FloorSnapshot";
import type { ItemSchedule } from "../api/generated/ItemSchedule";
import type { ItemWarning } from "../api/generated/ItemWarning";
import { type ItemFilters, matchesFilters } from "../floor/dimming";
import type { StationSelection } from "./selectedStation";
import { stationExplanation } from "./stationExplanation";

const props = defineProps<{
  factory: Factory;
  snapshot: FloorSnapshot;
  selection: StationSelection;
  filters: ItemFilters;
}>();
const emit = defineEmits<{ close: [] }>();

const SCHEDULE: Record<ItemSchedule, string> = {
  late: "Late",
  at_risk: "At risk",
  on_track: "On track",
  none: "No schedule",
};

function warningWords(warning: ItemWarning): string {
  switch (warning.kind) {
    case "several_steps":
      return "On several steps at once";
    case "check_failed":
      return `Fails the check “${warning.check}”`;
    case "no_merge_request":
      return "No merge request";
    case "no_reviewer":
      return `No reviewer on ${warning.repository}`;
    case "no_due_date":
      return "No due date";
  }
}

function days(value: number): string {
  return `${Math.round(value * 10) / 10}`;
}

const featureTitles = computed(() => new Map(props.snapshot.features.map((feature) => [feature.feature_id, feature.title])));

const view = computed(() => {
  const line = props.factory.lines.find((candidate) => candidate.key === props.selection.lineKey);
  const step = line?.steps.find((candidate) => candidate.label === props.selection.stepLabel);
  const station = props.snapshot.lines
    .find((candidate) => candidate.key === props.selection.lineKey)
    ?.stations.find((candidate) => candidate.step_label === props.selection.stepLabel);
  if (!line || !step || !station) {
    return null;
  }
  const rows = station.items
    .filter((item) => matchesFilters(item, props.filters))
    .map((item: FloorItem) => ({
      item,
      assignees: item.assignees.length > 0 ? item.assignees.join(", ") : "Unassigned",
      place: item.place === "in_work" ? "In work" : "Waiting",
      age: `${days(item.days_in_step)} d of ${days(item.expected_days)} d`,
      schedule: SCHEDULE[item.schedule],
      features: item.features.length > 0 ? item.features.map((id) => featureTitles.value.get(id) ?? `Feature ${id}`) : ["No feature"],
      warnings: item.warnings.map(warningWords),
    }));
  return {
    title: `${line.name} · ${step.name}`,
    label: step.label,
    explanation: stationExplanation(props.factory, line.key, step, station),
    rows,
    hidden: station.items.length - rows.length,
  };
});

const list = ref<HTMLElement | null>(null);
watch(
  () => props.selection.workItemId,
  async (id) => {
    if (id === null) {
      return;
    }
    await nextTick();
    list.value?.querySelector(`[data-item="${id}"]`)?.scrollIntoView({ block: "nearest" });
  },
  { immediate: true },
);
</script>

<template>
  <aside v-if="view" class="panel" aria-label="Station">
    <header>
      <div class="heading">
        <h2>{{ view.title }}</h2>
        <code>{{ view.label }}</code>
      </div>
      <button type="button" class="close" aria-label="Close" @click="emit('close')">×</button>
    </header>
    <p class="explanation">{{ view.explanation }}</p>
    <ul ref="list" class="items">
      <li
        v-for="row in view.rows"
        :key="row.item.work_item_id"
        :data-item="row.item.work_item_id"
        :class="{ highlighted: row.item.work_item_id === selection.workItemId }"
      >
        <div class="first">
          <span class="iid">#{{ row.item.iid }}</span>
          <a :href="row.item.web_url" target="_blank" rel="noopener">{{ row.item.title }}</a>
        </div>
        <div class="facts">
          <span>{{ row.assignees }}</span>
          <span>{{ row.place }}</span>
          <span :class="`tone-${row.item.tone}`">{{ row.age }}</span>
          <span :class="`schedule-${row.item.schedule}`">{{ row.schedule }}</span>
        </div>
        <div class="chips">
          <span v-for="feature in row.features" :key="feature" class="chip">{{ feature }}</span>
          <a
            v-for="mergeRequest in row.item.merge_requests"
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
        <ul v-if="row.warnings.length > 0" class="warnings">
          <li v-for="warning in row.warnings" :key="warning">{{ warning }}</li>
        </ul>
      </li>
    </ul>
    <p v-if="view.hidden > 0" class="hidden">
      {{ view.hidden }} more {{ view.hidden === 1 ? "does" : "do" }} not match the filters.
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

.items {
  margin: 0;
  padding: 0;
  list-style: none;
}

.items > li {
  display: flex;
  flex-direction: column;
  gap: 5px;
  padding: 9px 6px;
  border-top: 1px solid var(--border);
  font-size: 14px;
}

.items > li.highlighted {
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

.schedule-late {
  color: #ff8a7a;
  font-weight: 600;
}

.schedule-at_risk {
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
