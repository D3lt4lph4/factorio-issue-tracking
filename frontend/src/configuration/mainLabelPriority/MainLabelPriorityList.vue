<script setup lang="ts">
// The priority between main labels: the first listed wins. It is shown once there is something to order.
import { type ComputedRef, computed } from "vue";
import type { WrittenFloorConfiguration } from "../../api/generated/WrittenFloorConfiguration";
import ChoiceField from "../field/ChoiceField.vue";
import type { FieldChoice } from "../field/fieldChoice";
import { withMovedPart } from "../list/movedPart";
import PartControls from "../list/PartControls.vue";
import { placeElementId } from "../place/place";
import PlaceFaults from "../place/PlaceFaults.vue";
import { unlistedMainLabels, withAddedMainLabel, withoutMainLabelAt } from "./mainLabelPriority";

interface MainLabelPriorityListProps {
  writtenFloorConfiguration: WrittenFloorConfiguration;
}
const props: Readonly<MainLabelPriorityListProps> = defineProps<MainLabelPriorityListProps>();

const addableMainLabels: ComputedRef<string[]> = computed((): string[] => unlistedMainLabels(props.writtenFloorConfiguration));
const addedFieldChoices: ComputedRef<FieldChoice[]> = computed((): FieldChoice[] => [
  { writtenValue: undefined, label: "Choose one" },
  ...addableMainLabels.value.map((mainLabel: string): FieldChoice => ({ writtenValue: mainLabel, label: mainLabel })),
]);
/** One main label alone has nothing to win over. */
const hasSomethingToOrder: ComputedRef<boolean> = computed(
  (): boolean => props.writtenFloorConfiguration.main_label_priority.length > 0 || addableMainLabels.value.length > 1,
);

function addMainLabel(mainLabel: string | undefined): void {
  if (mainLabel !== undefined) {
    props.writtenFloorConfiguration.main_label_priority = withAddedMainLabel(props.writtenFloorConfiguration.main_label_priority, mainLabel);
  }
}

function moveMainLabel(movedIndex: number, takenIndex: number): void {
  props.writtenFloorConfiguration.main_label_priority = withMovedPart(props.writtenFloorConfiguration.main_label_priority, { movedIndex, takenIndex });
}

function removeMainLabel(removedPosition: number): void {
  props.writtenFloorConfiguration.main_label_priority = withoutMainLabelAt(props.writtenFloorConfiguration.main_label_priority, removedPosition);
}
</script>

<template>
  <section v-if="hasSomethingToOrder" class="card">
    <h2>Priority between main labels</h2>
    <p class="hint">A work item carrying two main labels goes to a line of the one listed higher.</p>
    <ol v-if="writtenFloorConfiguration.main_label_priority.length > 0">
      <li v-for="(mainLabel, listPosition) in writtenFloorConfiguration.main_label_priority" :id="placeElementId(['main_label_priority', listPosition])" :key="listPosition">
        <span class="main-label">{{ mainLabel }}</span>
        <PartControls
          :part-name="mainLabel"
          :can-move-up="listPosition > 0"
          :can-move-down="listPosition < writtenFloorConfiguration.main_label_priority.length - 1"
          removable
          @move-up="moveMainLabel(listPosition, listPosition - 1)"
          @move-down="moveMainLabel(listPosition, listPosition + 1)"
          @remove="removeMainLabel(listPosition)"
        />
        <PlaceFaults class="entry-faults" :place="['main_label_priority', listPosition]" />
      </li>
    </ol>
    <ChoiceField
      v-if="addableMainLabels.length > 0"
      class="added-main-label"
      label="Add a main label"
      :model-value="undefined"
      :field-choices="addedFieldChoices"
      :place="['main_label_priority']"
      @update:model-value="addMainLabel"
    />
  </section>
</template>

<style scoped>
ol {
  margin: 0;
  padding: 0;
  list-style: none;
}

li {
  display: grid;
  grid-template-columns: minmax(0, 1fr) auto;
  align-items: center;
  gap: 4px 8px;
  max-width: 520px;
}

.main-label {
  font-size: 14px;
  overflow-wrap: anywhere;
}

.entry-faults {
  grid-column: 1 / -1;
}

.added-main-label {
  max-width: 520px;
}
</style>
