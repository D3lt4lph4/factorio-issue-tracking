<script setup lang="ts">
// One card per feature: its open work items, released out of total, a progress bar, and whether it moves, is not started yet or where it is stuck.
// A last card counts the open work items belonging to no feature.
// Tapping a card selects or clears that feature (or the work items of no feature); its "GitLab" link opens the feature there in a new tab.
import { computed } from "vue";
import type { Factory } from "../api/generated/Factory";
import type { FeatureProgress } from "../api/generated/FeatureProgress";
import { cardProgress } from "./featureCounts";
import { featureLink } from "./featureLink";
import { selectedFeature, toggleFeature } from "./selectedFeature";

const props = defineProps<{ factory: Factory; features: FeatureProgress[]; withoutFeature: number }>();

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
      link: featureLink(feature.web_url),
      progress: cardProgress(feature),
      share: total === 0 ? 0 : (feature.released / total) * 100,
      stuck: feature.stuck ? `Stuck in ${stepName(feature.stuck.line_key, feature.stuck.step_label)}` : null,
      notStarted: feature.open > 0 && feature.open === feature.not_started,
      empty: total === 0,
    };
  }),
);
</script>

<template>
  <div class="cards">
    <div v-for="card in cards" :key="card.id" class="card" :class="{ selected: selectedFeature === card.id }">
      <button type="button" class="select" :aria-pressed="selectedFeature === card.id" @click="toggleFeature(card.id)">
        <span class="top">
          <span class="title">{{ card.title }}</span>
          <span class="state" :class="{ stuck: card.stuck, idle: card.empty }">
            {{ card.stuck ?? (card.empty ? "No work item" : card.notStarted ? "Not started" : "Moving") }}
          </span>
        </span>
        <span class="bar"><span class="fill" :style="{ width: `${card.share}%` }" /></span>
        <span class="progress">{{ card.progress }}</span>
      </button>
      <a
        v-if="card.link"
        class="open"
        :href="card.link"
        target="_blank"
        rel="noopener"
        :aria-label="`Open ${card.title} in GitLab`"
      >
        GitLab ↗
      </a>
    </div>
    <div class="card" :class="{ selected: selectedFeature === 'none' }">
      <button type="button" class="select" :aria-pressed="selectedFeature === 'none'" @click="toggleFeature('none')">
        <span class="top"><span class="title">No epic</span></span>
        <span class="progress">{{ withoutFeature }} open</span>
      </button>
    </div>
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
  position: relative;
  flex: 1 0 210px;
  max-width: 300px;
  border-radius: 8px;
  border: 1px solid var(--border);
  background: var(--surface);
}

.card.selected {
  border-color: var(--selection);
  box-shadow: 0 0 0 2px var(--selection);
}

.select {
  width: 100%;
  display: flex;
  flex-direction: column;
  gap: 6px;
  padding: 9px 11px;
  border: none;
  border-radius: 8px;
  background: transparent;
  color: var(--text);
  font: inherit;
  text-align: left;
  cursor: pointer;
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

/* The link sits on the progress line, at the right, outside the button so both stay reachable. */
.open {
  position: absolute;
  right: 11px;
  bottom: 8px;
  font-size: 12px;
  color: var(--text-soft);
  text-decoration: none;
}

.open:hover,
.open:focus-visible {
  color: var(--text);
  text-decoration: underline;
}

@media (max-width: 760px) {
  .card {
    flex: 0 0 72%;
  }

  .select {
    gap: 4px;
    padding: 7px 10px;
  }

  .open {
    bottom: 6px;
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

.state.idle {
  background: #2b3038;
  color: var(--muted);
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
  /* Room for the GitLab link on the same line. */
  padding-right: 64px;
  font-size: 12px;
  color: var(--muted);
  font-variant-numeric: tabular-nums;
}
</style>
