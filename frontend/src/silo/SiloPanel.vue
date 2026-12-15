<script setup lang="ts">
// The selected silo, or the platform of a line that ships by train: its line, the rocket or train being loaded with the work items it carries (the most recently released first),
// and one line per rocket already launched. It must not hold the selection; it is given it.
import { computed } from "vue";
import type { Factory } from "../api/generated/Factory";
import type { FloorSnapshot } from "../api/generated/FloorSnapshot";
import { dayAndMonth, launchLines, siloHeadline } from "./rocketWords";
import type { SiloSelection } from "./selectedSilo";

const props = defineProps<{
  factory: Factory;
  snapshot: FloorSnapshot;
  selection: SiloSelection;
}>();
const emit = defineEmits<{ close: [] }>();

const view = computed(() => {
  const line = props.factory.lines.find((candidate) => candidate.key === props.selection.lineKey);
  const floor = props.snapshot.lines.find((candidate) => candidate.key === props.selection.lineKey);
  if (!line || !floor) {
    return null;
  }
  const byTrain = line.ships_by === "train";
  return {
    title: `${line.name} · ${byTrain ? "Train platform" : "Rocket silo"}`,
    earlier: byTrain ? "Earlier departures" : "Earlier launches",
    headline: siloHeadline(floor.silo, floor.silo.total),
    rows: floor.silo.loading_items.map((item) => ({
      item,
      assignees: item.assignees.length > 0 ? item.assignees.join(", ") : "Unassigned",
      released: `Released ${dayAndMonth(item.closed_at)}`,
    })),
    launches: launchLines(floor.silo, byTrain ? "Departed" : "Launched"),
    total: `${floor.silo.total} in all.`,
  };
});
</script>

<template>
  <aside v-if="view" class="panel" aria-label="Rocket silo">
    <header>
      <h2>{{ view.title }}</h2>
      <button type="button" class="close" aria-label="Close" @click="emit('close')">×</button>
    </header>
    <p class="headline">{{ view.headline }}</p>
    <ul class="items">
      <li v-for="row in view.rows" :key="row.item.work_item_id">
        <div class="first">
          <span class="iid">#{{ row.item.iid }}</span>
          <a :href="row.item.web_url" target="_blank" rel="noopener">{{ row.item.title }}</a>
        </div>
        <div class="facts">
          <span>{{ row.assignees }}</span>
          <span>{{ row.released }}</span>
        </div>
      </li>
    </ul>
    <template v-if="view.launches.length > 0">
      <h3>{{ view.earlier }}</h3>
      <ul class="launches">
        <li v-for="launch in view.launches" :key="launch">{{ launch }}</li>
      </ul>
    </template>
    <p class="total">{{ view.total }}</p>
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

h3 {
  margin: 6px 0 0;
  font-size: 14px;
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

.headline {
  margin: 0;
  font-size: 14px;
  line-height: 1.45;
  color: var(--text-soft);
}

.items,
.launches {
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

.launches > li {
  padding: 5px 6px;
  font-size: 13px;
  color: var(--text-soft);
  font-variant-numeric: tabular-nums;
}

.total {
  margin: 0;
  font-size: 12px;
  color: var(--muted);
}
</style>
