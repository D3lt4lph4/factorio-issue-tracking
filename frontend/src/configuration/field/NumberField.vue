<script setup lang="ts">
// A number. An `optional` one left empty is not written at all; a required one left empty is no number (NaN), which a save refuses.
import type { ModelRef } from "vue";
import type { Place } from "../place/place";
import FieldFrame from "./FieldFrame.vue";

interface NumberFieldProps {
  label: string;
  hint?: string;
  place: Place;
  placeholder?: string;
  optional?: boolean;
}
const props: Readonly<NumberFieldProps> = defineProps<NumberFieldProps>();
const amount: ModelRef<number | undefined> = defineModel<number>();

function takeTypedAmount(typingEvent: Event): void {
  const { value: typedText, valueAsNumber: typedAmount }: HTMLInputElement = typingEvent.target as HTMLInputElement;
  amount.value = props.optional && typedText === "" ? undefined : typedAmount;
}
</script>

<template>
  <FieldFrame v-slot="{ controlId }" :label="label" :hint="hint" :place="place">
    <input
      :id="controlId"
      type="number"
      min="0"
      step="any"
      inputmode="decimal"
      :placeholder="placeholder"
      :value="Number.isNaN(amount) ? '' : amount"
      @input="takeTypedAmount"
    />
  </FieldFrame>
</template>
