<script setup lang="ts">
// Every fault, at the top of the page; each brings its field into view.
import type { PlacedFault } from "../api/generated/PlacedFault";
import { showPlace } from "./place/showPlace";

defineProps<{ placedFaults: PlacedFault[] }>();
</script>

<template>
  <ul class="faults" role="alert">
    <li v-for="(placedFault, faultIndex) in placedFaults" :key="faultIndex">
      <button type="button" @click="showPlace(placedFault.place)">{{ placedFault.message }}</button>
    </li>
  </ul>
</template>

<style scoped>
.faults {
  margin: 0;
  padding: 4px 14px;
  list-style: none;
  border: 1px solid var(--fault);
  border-radius: 10px;
}

li + li {
  border-top: 1px solid var(--border);
}

button {
  width: 100%;
  min-height: 40px;
  padding: 8px 0;
  border: none;
  background: transparent;
  text-align: left;
  font-size: 14px;
  font-weight: 400;
  line-height: 1.4;
  color: var(--fault);
  overflow-wrap: anywhere;
}

button:hover {
  text-decoration: underline;
}
</style>
