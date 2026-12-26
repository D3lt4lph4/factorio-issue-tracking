<script setup lang="ts">
// A text. An `optional` one left empty is not written at all.
import type { ModelRef } from "vue";
import type { Place } from "../place/place";
import FieldFrame from "./FieldFrame.vue";

interface TextFieldProps {
  label: string;
  hint?: string;
  place: Place;
  placeholder?: string;
  optional?: boolean;
}
const props: Readonly<TextFieldProps> = defineProps<TextFieldProps>();
const text: ModelRef<string | undefined> = defineModel<string>();

function takeTypedText(typingEvent: Event): void {
  const typedText: string = (typingEvent.target as HTMLInputElement).value;
  text.value = props.optional && typedText === "" ? undefined : typedText;
}
</script>

<template>
  <FieldFrame v-slot="{ controlId }" :label="label" :hint="hint" :place="place">
    <input :id="controlId" type="text" autocapitalize="off" spellcheck="false" :placeholder="placeholder" :value="text" @input="takeTypedText" />
  </FieldFrame>
</template>
