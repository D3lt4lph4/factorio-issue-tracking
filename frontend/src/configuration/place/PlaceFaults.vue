<script setup lang="ts">
// The faults of one place, shown beside it; nothing when it has none.
import { type ComputedRef, computed } from "vue";
import type { PlacedFault } from "../../api/generated/PlacedFault";
import { shownPlacedFaults } from "../editedConfiguration";
import type { Place } from "./place";
import { faultsAtPlace } from "./faultsAtPlace";

interface PlaceFaultsProps {
  place: Place;
}
const props: Readonly<PlaceFaultsProps> = defineProps<PlaceFaultsProps>();

const placedFaults: ComputedRef<PlacedFault[]> = computed((): PlacedFault[] => faultsAtPlace(shownPlacedFaults.value, props.place));
</script>

<template>
  <p v-for="placedFault in placedFaults" :key="placedFault.message" class="fault">{{ placedFault.message }}</p>
</template>

<style scoped>
.fault {
  margin: 0;
  font-size: 13px;
  line-height: 1.4;
  color: var(--fault);
  overflow-wrap: anywhere;
}
</style>
