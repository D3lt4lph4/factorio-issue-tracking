<script setup lang="ts">
// One card per feature: released out of total, a progress bar, and whether it moves, is not started yet or where it is stuck. Tapping a card selects or clears that feature.
import { computed } from "vue";
import type { Factory } from "../api/generated/Factory";
import type { FeatureProgress } from "../api/generated/FeatureProgress";
import { selectedFeature, toggleFeature } from "./selectedFeature";

const props = defineProps<{ factory: Factory; features: FeatureProgress[] }>();

function stepName(lineKey: string, stepLabel: string): string {
  const line = props.factory.lines.find((candidate) => candidate.key === lineKey);
  return line?.steps.find((step) => step.label === stepLabel)?.name ?? stepLabel;
}

const cards = computed(() =>
  props.features.map((feature) => {
    const total = feature.released + feature.open;
    return {
      id: feature.feature_id,
      title: feature.title,
      progress: `${feature.released} of ${total} work items released`,
      share: total === 0 ? 0 : (feature.released / total) * 100,
      stuck: feature.stuck ? `Stuck in ${stepName(feature.stuck.line_key, feature.stuck.step_label)}` : null,
      notStarted: feature.open > 0 && feature.open === feature.not_started,
    };
  }),
);
</script>

<template>
  <div class="cards">
    <button
      v-for="card in cards"
      :key="card.id"
      type="button"
      class="card"
      :aria-pressed="selectedFeature === card.id"
      @click="toggleFeature(card.id)"
    >
      <span class="top">
        <span class="title">{{ card.title }}</span>
        <span class="state" :class="{ stuck: card.stuck }">{{ card.stuck ?? (card.notStarted ? "Not started" : "Moving") }}</span>
      </span>
      <span class="bar"><span class="fill" :style="{ width: `${card.share}%` }" /></span>
      <span class="progress">{{ card.progress }}</span>
    </button>
  </div>
</template>

<style scoped>
.cards {
  display: flex;
  gap: 8px;
  overflow-x: auto;
  scrollbar-width: thin;
}

.card {
  flex: 1 0 210px;
  max-width: 300px;
  display: flex;
  flex-direction: column;
  gap: 6px;
  padding: 9px 11px;
  border-radius: 8px;
  border: 1px solid var(--border);
  background: var(--surface);
  color: var(--text);
  font: inherit;
  text-align: left;
  cursor: pointer;
}

.card[aria-pressed="true"] {
  border-color: var(--selection);
  box-shadow: 0 0 0 2px var(--selection);
}

.top {
  display: flex;
  justify-content: space-between;
  align-items: baseline;
  gap: 8px;
}

.title {
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  font-size: 14px;
  font-weight: 600;
}

@media (max-width: 760px) {
  .card {
    flex: 0 0 72%;
    gap: 4px;
    padding: 7px 10px;
  }
}

.state {
  flex: none;
  font-size: 11px;
  font-weight: 600;
  padding: 2px 7px;
  border-radius: 999px;
  background: #1f3a2c;
  color: #8fe0b2;
}

.state.stuck {
  background: #4a1f1a;
  color: #ffb3a6;
}

.bar {
  display: block;
  height: 6px;
  border-radius: 3px;
  background: #2b3038;
  overflow: hidden;
}

.fill {
  display: block;
  height: 100%;
  background: #5aa7e0;
}

.progress {
  font-size: 12px;
  color: var(--muted);
  font-variant-numeric: tabular-nums;
}
</style>
