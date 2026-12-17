<script setup lang="ts">
// The selected stray work items: the ones spilled beside a line, the ones in its parked tank, or an ore patch. Its title, why they are there, and the items,
// the longest untouched first, each with its labels (hiding those that do not match the filters); an ore patch lists them under their project. It must not hold the selection; it is given it.
import { computed } from "vue";
import type { Factory } from "../api/generated/Factory";
import type { FloorSnapshot } from "../api/generated/FloorSnapshot";
import type { StrayItem } from "../api/generated/StrayItem";
import { type ItemFilters, matchesFilters } from "../floor/dimming";
import { itemsByProject } from "./itemsByProject";
import type { StraySelection } from "./selectedStray";
import { lastTouched, oreSentence, oreTitle, parkedSentence, parkedTitle, spillSentence, spillTitle } from "./strayWords";

const props = defineProps<{
  factory: Factory;
  snapshot: FloorSnapshot;
  selection: StraySelection;
  filters: ItemFilters;
}>();
const emit = defineEmits<{ close: [] }>();

function found(): { title: string; sentence: string; items: StrayItem[]; byProject: boolean } | null {
  const selection = props.selection;
  if (selection.kind === "ore") {
    const patch = props.snapshot.ore.find((candidate) => candidate.name === selection.name);
    return patch ? { title: oreTitle(patch.name), sentence: oreSentence(patch.count), items: patch.items, byProject: true } : null;
  }
  const line = props.factory.lines.find((candidate) => candidate.key === selection.lineKey);
  if (selection.kind === "parked") {
    const tank = props.snapshot.lines
      .find((candidate) => candidate.key === selection.lineKey)
      ?.parked.find((candidate) => candidate.label === selection.label);
    return line && tank
      ? { title: parkedTitle(line.name, tank.name), sentence: parkedSentence(tank.items.length, tank.label), items: tank.items, byProject: false }
      : null;
  }
  const spilled = props.snapshot.lines.find((candidate) => candidate.key === selection.lineKey)?.spilled;
  return line && spilled
    ? { title: spillTitle(line.name), sentence: spillSentence(spilled.length, line.category), items: spilled, byProject: false }
    : null;
}

const view = computed(() => {
  const strays = found();
  const shown = strays?.items.filter((item) => matchesFilters(item, props.filters)) ?? [];
  return (
    strays && {
      title: strays.title,
      sentence: strays.sentence,
      hidden: strays.items.length - shown.length,
      groups: (strays.byProject ? itemsByProject(shown) : [{ project: null, items: shown }]).map((group) => ({
        project: group.project,
        rows: group.items.map((item) => ({
          item,
          assignees: item.assignees.length > 0 ? item.assignees.join(", ") : "Unassigned",
          touched: lastTouched(item),
        })),
      })),
    }
  );
});
</script>

<template>
  <aside v-if="view" class="panel" aria-label="Work items on no line">
    <header>
      <h2>{{ view.title }}</h2>
      <button type="button" class="close" aria-label="Close" @click="emit('close')">×</button>
    </header>
    <p class="sentence">{{ view.sentence }}</p>
    <section v-for="group in view.groups" :key="group.project ?? ''">
      <h3 v-if="group.project">{{ group.project }} <span class="count">{{ group.rows.length }}</span></h3>
      <ul class="items">
      <li v-for="row in group.rows" :key="row.item.work_item_id">
        <div class="first">
          <span class="iid">#{{ row.item.iid }}</span>
          <a :href="row.item.web_url" target="_blank" rel="noopener">{{ row.item.title }}</a>
        </div>
        <div class="facts">
          <span v-if="!group.project">{{ row.item.project_path }}</span>
          <span>{{ row.assignees }}</span>
          <span>{{ row.touched }}</span>
        </div>
        <div v-if="row.item.labels.length > 0" class="chips">
          <span v-for="label in row.item.labels" :key="label" class="chip">{{ label }}</span>
        </div>
      </li>
      </ul>
    </section>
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
