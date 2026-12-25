<script setup lang="ts">
// One value of a closed set.
import { computed } from "vue";
import type { Place } from "../place/place";
import { choicesWithWritten, type FieldChoice } from "./fieldChoice";
import FieldFrame from "./FieldFrame.vue";

const props = defineProps<{ label: string; hint?: string; place: Place; fieldChoices: FieldChoice[] }>();
const chosenValue = defineModel<string>();

const shownFieldChoices = computed<FieldChoice[]>(() => choicesWithWritten(props.fieldChoices, chosenValue.value));
</script>

<template>
  <FieldFrame v-slot="{ controlId }" :label="label" :hint="hint" :place="place">
    <select :id="controlId" v-model="chosenValue">
      <option v-for="fieldChoice in shownFieldChoices" :key="fieldChoice.label" :value="fieldChoice.writtenValue">{{ fieldChoice.label }}</option>
    </select>
  </FieldFrame>
</template>
