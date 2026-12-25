<script setup lang="ts">
// A text. An `optional` one left empty is not written at all.
import type { Place } from "../place/place";
import FieldFrame from "./FieldFrame.vue";

const props = defineProps<{ label: string; hint?: string; place: Place; placeholder?: string; optional?: boolean }>();
const text = defineModel<string>();

function takeTypedText(typingEvent: Event): void {
  const typedText = (typingEvent.target as HTMLInputElement).value;
  text.value = props.optional && typedText === "" ? undefined : typedText;
}
</script>

<template>
  <FieldFrame v-slot="{ controlId }" :label="label" :hint="hint" :place="place">
    <input :id="controlId" type="text" autocapitalize="off" spellcheck="false" :placeholder="placeholder" :value="text" @input="takeTypedText" />
  </FieldFrame>
</template>
