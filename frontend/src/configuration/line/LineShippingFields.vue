<script setup lang="ts">
// How a line ships what it finished, and what is said only of a line shipping by train: which way it flows, and the group it is drawn with.
import { computed } from "vue";
import type { WrittenLine } from "../../api/generated/WrittenLine";
import ChoiceField from "../field/ChoiceField.vue";
import type { FieldChoice } from "../field/fieldChoice";
import TextField from "../field/TextField.vue";
import type { Place } from "../place/place";

const props = defineProps<{ writtenLine: WrittenLine; linePlace: Place }>();

const SHIPPING_FIELD_CHOICES: FieldChoice[] = [
  { writtenValue: undefined, label: "Rocket" },
  { writtenValue: "train", label: "Train" },
];
const FLOW_FIELD_CHOICES: FieldChoice[] = [
  { writtenValue: undefined, label: "Down" },
  { writtenValue: "up", label: "Up" },
];

const shipsByTrain = computed(() => props.writtenLine.ships_by === "train");

/** Only a line shipping by train may say which way it flows. */
function takeShipping(chosenShipping: string | undefined): void {
  props.writtenLine.ships_by = chosenShipping;
  if (chosenShipping !== "train") {
    props.writtenLine.flows = undefined;
  }
}
</script>

<template>
  <!-- `rocket` and `down` are what is meant when nothing is written: shown as that. -->
  <ChoiceField
    :model-value="writtenLine.ships_by === 'rocket' ? undefined : writtenLine.ships_by"
    label="Ships by"
    :field-choices="SHIPPING_FIELD_CHOICES"
    :place="[...linePlace, 'ships_by']"
    @update:model-value="takeShipping"
  />
  <ChoiceField
    v-if="shipsByTrain || writtenLine.flows"
    :model-value="writtenLine.flows === 'down' ? undefined : writtenLine.flows"
    label="Flows"
    :field-choices="FLOW_FIELD_CHOICES"
    :place="[...linePlace, 'flows']"
    @update:model-value="writtenLine.flows = $event"
  />
  <TextField
    v-if="shipsByTrain || writtenLine.group"
    v-model="writtenLine.group"
    label="Group"
    optional
    hint="Lines in a row naming the same group are drawn together."
    :place="[...linePlace, 'group']"
  />
</template>
