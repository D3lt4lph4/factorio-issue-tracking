<script setup lang="ts">
// The field of a key: taken when the cursor leaves it, not at each letter, since what refers to the thing follows its key.
import { type ComputedRef, type EmitFn, computed } from "vue";
import FieldFrame from "../field/FieldFrame.vue";
import type { Place } from "../place/place";
import { forgetRefusedKeyAt, refusedKeyAt, refuseKey } from "./refusedKeys";

interface KeyFieldProps {
  label: string;
  hint?: string;
  place: Place;
  currentKey: string;
  refusalOf: (typedKey: string) => string | null;
}
const props: Readonly<KeyFieldProps> = defineProps<KeyFieldProps>();

interface KeyFieldEvents {
  rename: [newKey: string];
}
const emit: EmitFn<KeyFieldEvents> = defineEmits<KeyFieldEvents>();

const shownKey: ComputedRef<string> = computed(() => refusedKeyAt(props.place)?.typedKey ?? props.currentKey);

function takeTypedKey(changeEvent: Event): void {
  const typedKey: string = (changeEvent.target as HTMLInputElement).value.trim();
  const refusalMessage: string | null = props.refusalOf(typedKey);
  if (refusalMessage !== null) {
    refuseKey({ typedKey, placedFault: { message: refusalMessage, place: props.place } });
    return;
  }
  forgetRefusedKeyAt(props.place);
  if (typedKey !== props.currentKey) {
    emit("rename", typedKey);
  }
}
</script>

<template>
  <FieldFrame v-slot="{ controlId }" :label="label" :hint="hint" :place="place">
    <input :id="controlId" type="text" autocapitalize="off" spellcheck="false" :value="shownKey" @change="takeTypedKey" />
  </FieldFrame>
</template>
