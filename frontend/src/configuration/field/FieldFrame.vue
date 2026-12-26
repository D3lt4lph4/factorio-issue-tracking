<script setup lang="ts">
// What surrounds the control of every field: its label, its hint and the faults of its place. The control goes in the slot.
import { type ComputedRef, computed } from "vue";
import { shownPlacedFaults } from "../editedConfiguration";
import { type Place, placeElementId } from "../place/place";
import { faultsAtPlace } from "../place/faultsAtPlace";
import PlaceFaults from "../place/PlaceFaults.vue";

interface FieldFrameProps {
  label: string;
  hint?: string;
  place: Place;
}
const props: Readonly<FieldFrameProps> = defineProps<FieldFrameProps>();

const elementId: ComputedRef<string> = computed((): string => placeElementId(props.place));
const isFaulty: ComputedRef<boolean> = computed((): boolean => faultsAtPlace(shownPlacedFaults.value, props.place).length > 0);
</script>

<template>
  <div :id="elementId" class="field" :class="{ faulty: isFaulty }">
    <label :for="`${elementId}/control`">{{ label }}</label>
    <slot :control-id="`${elementId}/control`" />
    <p v-if="hint" class="hint">{{ hint }}</p>
    <PlaceFaults :place="place" />
  </div>
</template>

<style scoped>
.field {
  display: flex;
  flex-direction: column;
  gap: 4px;
  min-width: 0;
}

label {
  font-size: 12px;
  color: var(--muted);
}

.hint {
  margin: 0;
  font-size: 12px;
  line-height: 1.35;
  color: var(--muted);
}
</style>
