<script setup lang="ts">
// One value of a closed set.
import { type ComputedRef, type ModelRef, computed } from "vue";
import type { Place } from "../place/place";
import { choicesWithWritten, type FieldChoice } from "./fieldChoice";
import FieldFrame from "./FieldFrame.vue";

interface ChoiceFieldProps {
  label: string;
  hint?: string;
  place: Place;
  fieldChoices: FieldChoice[];
}
const props: Readonly<ChoiceFieldProps> = defineProps<ChoiceFieldProps>();
const chosenValue: ModelRef<string | undefined> = defineModel<string>();

const shownFieldChoices: ComputedRef<FieldChoice[]> = computed((): FieldChoice[] => choicesWithWritten(props.fieldChoices, chosenValue.value));
</script>

<template>
  <FieldFrame v-slot="{ controlId }" :label="label" :hint="hint" :place="place">
    <select :id="controlId" v-model="chosenValue">
      <option v-for="fieldChoice in shownFieldChoices" :key="fieldChoice.label" :value="fieldChoice.writtenValue">{{ fieldChoice.label }}</option>
    </select>
  </FieldFrame>
</template>
