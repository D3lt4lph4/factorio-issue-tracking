<script setup lang="ts">
// The selected storage: its line and name, scoped label, how full it is, and its work items in the order they should be started
// (hiding those that do not match the filters). It must not hold the selection or the filters; it is given them.
import { computed } from "vue";
import type { Factory } from "../api/generated/Factory";
import type { FloorSnapshot } from "../api/generated/FloorSnapshot";
import type { StorageFloor } from "../api/generated/StorageFloor";
import { type ItemFilters, matchesFilters } from "../floor/dimming";
import { warningWords } from "../station/warningWords";
import type { StorageSelection } from "./selectedStorage";

const props = defineProps<{
  factory: Factory;
  snapshot: FloorSnapshot;
  selection: StorageSelection;
  filters: ItemFilters;
}>();
const emit = defineEmits<{ close: [] }>();

function fill(storage: StorageFloor): string {
  if (storage.count === 0) {
    return "Nothing waits here.";
  }
  if (storage.capacity === null) {
    return `${storage.count} not started, highest priority first.`;
  }
  if (storage.overflowing) {
    return `${storage.count} not started: ${storage.count - storage.capacity} over its capacity of ${storage.capacity}. Highest priority first.`;
  }
  return `${storage.count} not started, out of a capacity of ${storage.capacity}. Highest priority first.`;
}

const featureTitles = computed(() => new Map(props.snapshot.features.map((feature) => [feature.feature_id, feature.title])));

const view = computed(() => {
  const line = props.factory.lines.find((candidate) => candidate.key === props.selection.lineKey);
  const storage = props.snapshot.lines.find((candidate) => candidate.key === props.selection.lineKey)?.storage;
  if (!line || !storage) {
    return null;
  }
  const rows = storage.items
    .filter((item) => matchesFilters(item, props.filters))
    .map((item) => ({
      item,
      priority: item.priority === null ? "No priority" : `Priority ${item.priority}`,
      assignees: item.assignees.length > 0 ? item.assignees.join(", ") : "Unassigned",
      age: `Stored ${Math.round(item.days_in_storage)} d`,
      features: item.features.length > 0 ? item.features.map((id) => featureTitles.value.get(id) ?? `Feature ${id}`) : ["No feature"],
      warnings: item.warnings.map(warningWords),
    }));
  return {
    title: `${line.name} · ${storage.name}`,
    label: storage.label,
    fill: fill(storage),
    overflowing: storage.overflowing,
    rows,
    hidden: storage.items.length - rows.length,
  };
});
</script>

<template>
  <aside v-if="view" class="panel" aria-label="Storage">
    <header>
      <div class="heading">
        <h2>{{ view.title }}</h2>
        <code>{{ view.label }}</code>
      </div>
      <button type="button" class="close" aria-label="Close" @click="emit('close')">×</button>
    </header>
    <p class="fill" :class="{ overflowing: view.overflowing }">{{ view.fill }}</p>
    <ul class="items">
      <li v-for="row in view.rows" :key="row.item.work_item_id">
        <div class="first">
          <span class="iid">#{{ row.item.iid }}</span>
          <a :href="row.item.web_url" target="_blank" rel="noopener">{{ row.item.title }}</a>
        </div>
        <div class="facts">
          <span :class="{ prioritised: row.item.priority !== null }">{{ row.priority }}</span>
          <span>{{ row.assignees }}</span>
          <span>{{ row.age }}</span>
        </div>
        <div class="chips">
          <span v-for="feature in row.features" :key="feature" class="chip">{{ feature }}</span>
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

.fill {
  margin: 0;
  font-size: 14px;
  line-height: 1.45;
  color: var(--text-soft);
}

.fill.overflowing {
  color: #ffb08a;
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
