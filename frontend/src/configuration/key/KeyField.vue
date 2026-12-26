<script setup lang="ts">
// The field where a thing is given another key: the key of a line or a client, or the name of a factory, which is its key.
import { type ComputedRef, type EmitFn, computed } from "vue";
import FieldFrame from "../field/FieldFrame.vue";
import type { Place } from "../place/place";
import { clearRefusedKeyFromField, leaveRefusedKeyInFieldWithMessage, refusedKeyLeftInField } from "./refusedKeysLeftInFields";

interface KeyFieldProps {
  label: string;
  hint?: string;
  place: Place;
  currentKey: string;
  /** Null when the thing can have the typed key. */
  refusalMessageOf: (typedKey: string) => string | null;
}
const props: Readonly<KeyFieldProps> = defineProps<KeyFieldProps>();

interface KeyFieldEvents {
  rename: [newKey: string];
}
const emit: EmitFn<KeyFieldEvents> = defineEmits<KeyFieldEvents>();

const refusedOrCurrentKey: ComputedRef<string> = computed((): string => refusedKeyLeftInField(props.place)?.typedKey ?? props.currentKey);

/** Not at each letter: everything that refers to the thing follows its key. */
function renameOnLeavingFieldOrShowWhyNot(changeEvent: Event): void {
  const typedKey: string = (changeEvent.target as HTMLInputElement).value.trim();
  const refusalMessage: string | null = props.refusalMessageOf(typedKey);
  if (refusalMessage === null) {
    renameThing(typedKey);
  } else {
    leaveRefusedKeyInFieldWithMessage({ typedKey, placedFault: { message: refusalMessage, place: props.place } });
  }
}

function renameThing(newKey: string): void {
  clearRefusedKeyFromField(props.place);
  if (newKey !== props.currentKey) {
    emit("rename", newKey);
  }
}
</script>

<template>
  <FieldFrame v-slot="{ controlId }" :label="label" :hint="hint" :place="place">
    <!-- The browser tells of a `change` when the cursor leaves the field or Enter is pressed. -->
    <input :id="controlId" type="text" autocapitalize="off" spellcheck="false" :value="refusedOrCurrentKey" @change="renameOnLeavingFieldOrShowWhyNot" />
  </FieldFrame>
</template>
