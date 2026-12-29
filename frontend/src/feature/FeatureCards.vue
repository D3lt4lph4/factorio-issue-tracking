<script setup lang="ts">
// The cards of the features, and a last one for the open work items belonging to no feature. Tapping a card selects or clears it.
import { type ComputedRef, computed } from "vue";
import type { FloorConfiguration } from "../api/generated/FloorConfiguration";
import type { FeatureProgress } from "../api/generated/FeatureProgress";
import type { Line } from "../api/generated/Line";
import { configuredLine } from "../floor/configuredLine";
import type { FeatureChoice } from "../floor/dimming";
import { FeatureChoiceKind } from "../floor/FeatureChoiceKind";
import { cardProgress } from "./featureCounts";
import { featureLink } from "./featureLink";
import { featureStateWords } from "./featureStateWords";
import { isSelectedFeature, toggleFeature } from "./selectedFeature";
import type { Step } from "../api/generated/Step";

interface FeatureCardsProps {
  floorConfiguration: FloorConfiguration;
  featureProgresses: FeatureProgress[];
  openWorkItemCountWithoutFeature: number;
}
const props: Readonly<FeatureCardsProps> = defineProps<FeatureCardsProps>();

function stepName(lineKey: string, stepLabel: string): string {
  const line: Line | undefined = configuredLine(props.floorConfiguration, lineKey);
  return line?.steps.find((step: Step): boolean => step.label === stepLabel)?.name ?? stepLabel;
}

const noFeatureChoice: FeatureChoice = { kind: FeatureChoiceKind.None };

/** A feature as its card shows it. */
interface FeatureCard {
  id: string;
  /** What tapping the card chooses. */
  featureChoice: FeatureChoice;
  title: string;
  link: string | null;
  progressText: string;
  releasedPercentage: number;
  stateWords: string;
  stuck: boolean;
  /** It has no work item, open or released. */
  empty: boolean;
}

const featureCards: ComputedRef<FeatureCard[]> = computed((): FeatureCard[] =>
  props.featureProgresses.map((featureProgress: FeatureProgress): FeatureCard => {
    const workItemCount: number = featureProgress.released_work_item_count + featureProgress.open_work_item_count;
    const stuckStepName: string | null = featureProgress.stuck_at ? stepName(featureProgress.stuck_at.line_key, featureProgress.stuck_at.step_label) : null;
    return {
      id: featureProgress.feature_id,
      featureChoice: { kind: FeatureChoiceKind.One, featureId: featureProgress.feature_id },
      title: featureProgress.title,
      link: featureLink(featureProgress.web_url),
      progressText: cardProgress(featureProgress),
      releasedPercentage: workItemCount === 0 ? 0 : (featureProgress.released_work_item_count / workItemCount) * 100,
      stateWords: featureStateWords(featureProgress, stuckStepName),
      stuck: featureProgress.stuck_at !== null,
      empty: workItemCount === 0,
    };
  }),
);
</script>

<template>
  <div class="cards">
    <div v-for="card in featureCards" :key="card.id" class="card" :class="{ selected: isSelectedFeature(card.featureChoice) }">
      <button type="button" class="select" :aria-pressed="isSelectedFeature(card.featureChoice)" @click="toggleFeature(card.featureChoice)">
        <span class="top">
          <span class="title">{{ card.title }}</span>
          <span class="state" :class="{ stuck: card.stuck, idle: card.empty }">
            {{ card.stateWords }}
          </span>
        </span>
        <span class="bar"><span class="fill" :style="{ width: `${card.releasedPercentage}%` }" /></span>
        <span class="progress">{{ card.progressText }}</span>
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
    <div class="card" :class="{ selected: isSelectedFeature(noFeatureChoice) }">
      <button type="button" class="select" :aria-pressed="isSelectedFeature(noFeatureChoice)" @click="toggleFeature(noFeatureChoice)">
        <span class="top"><span class="title">No epic</span></span>
        <span class="progress">{{ openWorkItemCountWithoutFeature }} open</span>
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
