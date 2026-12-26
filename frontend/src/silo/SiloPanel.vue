<script setup lang="ts">
// The selected silo, or the platform of a line that ships by train: its line, the rocket or train being loaded with the work items it carries (the most recently released first),
// and one line per rocket already launched. It must not hold the selection; it is given it.
import { computed } from "vue";
import type { FloorConfiguration } from "../api/generated/FloorConfiguration";
import type { FloorSnapshot } from "../api/generated/FloorSnapshot";
import { configuredLine } from "../floor/configuredLine";
import { lineFloorOf } from "../floor/lineFloorOf";
import { dayAndMonth, launchLines, siloHeadline } from "./rocketWords";
import type { SiloSelection } from "./selectedSilo";

const props = defineProps<{
  floorConfiguration: FloorConfiguration;
  floorSnapshot: FloorSnapshot;
  siloSelection: SiloSelection;
}>();
const emit = defineEmits<{ close: [] }>();

const siloDescription = computed(() => {
  const line = configuredLine(props.floorConfiguration, props.siloSelection.lineKey);
  const lineFloor = lineFloorOf(props.floorSnapshot, props.siloSelection.lineKey);
  if (!line || !lineFloor) {
    return null;
  }
  const shipsByTrain = line.ships_by === "train";
  const placeName = shipsByTrain ? "Train platform" : "Rocket silo";
  return {
    placeName,
    title: `${line.name} · ${placeName}`,
    launchesHeading: shipsByTrain ? "Earlier departures" : "Earlier launches",
    headline: siloHeadline(lineFloor.silo, lineFloor.silo.closed_work_item_count),
    listedWorkItems: lineFloor.silo.loading_rocket_work_items.map((rocketWorkItem) => ({
      workItem: rocketWorkItem,
      assignees: rocketWorkItem.assignees.length > 0 ? rocketWorkItem.assignees.join(", ") : "Unassigned",
      releasedOnText: `Released ${dayAndMonth(rocketWorkItem.closed_at)}`,
    })),
    launches: launchLines(lineFloor.silo, shipsByTrain ? "Departed" : "Launched"),
    totalSentence: `${lineFloor.silo.closed_work_item_count} in all.`,
  };
});
</script>

<template>
  <aside v-if="siloDescription" class="panel" :aria-label="siloDescription.placeName">
    <header>
      <h2>{{ siloDescription.title }}</h2>
      <button type="button" class="close" aria-label="Close" @click="emit('close')">×</button>
    </header>
    <p class="headline">{{ siloDescription.headline }}</p>
    <ul class="work-items">
      <li v-for="listedWorkItem in siloDescription.listedWorkItems" :key="listedWorkItem.workItem.work_item_id">
        <div class="first">
          <span class="iid">#{{ listedWorkItem.workItem.iid }}</span>
          <a :href="listedWorkItem.workItem.web_url" target="_blank" rel="noopener">{{ listedWorkItem.workItem.title }}</a>
        </div>
        <div class="facts">
          <span>{{ listedWorkItem.assignees }}</span>
          <span>{{ listedWorkItem.releasedOnText }}</span>
        </div>
      </li>
    </ul>
    <template v-if="siloDescription.launches.length > 0">
      <h3>{{ siloDescription.launchesHeading }}</h3>
      <ul class="launches">
        <li v-for="launch in siloDescription.launches" :key="launch">{{ launch }}</li>
      </ul>
    </template>
    <p class="total">{{ siloDescription.totalSentence }}</p>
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

.work-items,
.launches {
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
