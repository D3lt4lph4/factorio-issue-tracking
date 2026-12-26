<script setup lang="ts">
// One line of a factory: its name and its steps, and all its fields once opened.
import { type ComputedRef, computed } from "vue";
import type { WrittenFloorConfiguration } from "../../api/generated/WrittenFloorConfiguration";
import type { WrittenLine } from "../../api/generated/WrittenLine";
import { shownPlacedFaults } from "../editedConfiguration";
import { placeElementId } from "../place/place";
import { faultsWithinPlace } from "../place/faultsAtPlace";
import PlaceFaults from "../place/PlaceFaults.vue";
import LineFields from "./LineFields.vue";
import { openedLineKeys, toggleOpenedLine } from "./openedLineKeys";
import { shownLineName } from "./shownLineName";
import type { WrittenStep } from "../../api/generated/WrittenStep";

interface LineEditorProps {
  writtenFloorConfiguration: WrittenFloorConfiguration;
  lineKey: string;
  writtenLine: WrittenLine;
}
const props: Readonly<LineEditorProps> = defineProps<LineEditorProps>();

const linePlace: ComputedRef<string[]> = computed((): string[] => ["lines", props.lineKey]);
const isOpened: ComputedRef<boolean> = computed((): boolean => openedLineKeys.value.has(props.lineKey));
const isFaulty: ComputedRef<boolean> = computed((): boolean => faultsWithinPlace(shownPlacedFaults.value, linePlace.value).length > 0);
const stepNames: ComputedRef<string> = computed((): string => props.writtenLine.steps.map(({ name }: WrittenStep): string => name).join(" → "));
</script>

<template>
  <article :id="placeElementId(linePlace)" class="line" :class="{ faulty: isFaulty }">
    <div class="line-heading">
      <button type="button" class="opener" :aria-expanded="isOpened" @click="toggleOpenedLine(lineKey)">
        <span class="chevron" aria-hidden="true">{{ isOpened ? "▾" : "▸" }}</span>
        <span class="line-name">{{ shownLineName({ lineKey, writtenLine }) }}</span>
        <span v-if="!isOpened" class="step-names">{{ stepNames }}</span>
      </button>
      <slot name="controls" />
    </div>
    <PlaceFaults class="line-faults" :place="linePlace" />
    <LineFields v-if="isOpened" :written-floor-configuration="writtenFloorConfiguration" :line-key="lineKey" :written-line="writtenLine" />
  </article>
</template>

<style scoped>
.line {
  border: 1px solid var(--border);
  border-radius: 8px;
  background: var(--page);
}

.line.faulty {
  border-color: var(--fault);
}

.line-heading {
  display: flex;
  align-items: center;
}

.opener {
  flex: 1;
  min-width: 0;
  display: flex;
  align-items: center;
  gap: 8px;
  min-height: 44px;
  padding: 10px 12px;
  border: none;
  background: transparent;
  text-align: left;
}

.chevron {
  flex: none;
  width: 12px;
  color: var(--muted);
}

.line-name {
  flex: none;
  max-width: 100%;
  font-size: 15px;
  font-weight: 600;
}

.step-names {
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  font-size: 13px;
  font-weight: 400;
  color: var(--muted);
}

.line-faults {
  padding: 0 12px 10px;
}
</style>
