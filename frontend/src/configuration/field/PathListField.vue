<script setup lang="ts">
// The full paths of GitLab groups or projects.
import type { ModelRef } from "vue";
import { type Place, placeElementId } from "../place/place";
import PlaceFaults from "../place/PlaceFaults.vue";

defineProps<{ label: string; hint?: string; place: Place }>();
const paths: ModelRef<string[]> = defineModel<string[]>({ required: true });
</script>

<template>
  <div :id="placeElementId(place)" class="paths" role="group" :aria-label="label">
    <p class="label">{{ label }}</p>
    <div v-for="(_, pathIndex) in paths" :id="placeElementId([...place, pathIndex])" :key="pathIndex" class="path">
      <input v-model="paths[pathIndex]" type="text" autocapitalize="off" spellcheck="false" placeholder="group/sub-group" :aria-label="`${label} ${pathIndex + 1}`" />
      <button type="button" class="icon" :aria-label="`Remove ${paths[pathIndex]}`" @click="paths.splice(pathIndex, 1)">×</button>
      <PlaceFaults class="path-faults" :place="[...place, pathIndex]" />
    </div>
    <button type="button" class="add" @click="paths.push('')">+ Add</button>
    <p v-if="hint" class="hint">{{ hint }}</p>
    <PlaceFaults :place="place" />
  </div>
</template>

<style scoped>
.paths {
  display: flex;
  flex-direction: column;
  align-items: flex-start;
  gap: 4px;
  min-width: 0;
}

.label,
.hint {
  margin: 0;
  font-size: 12px;
  line-height: 1.35;
  color: var(--muted);
}

.path {
  display: grid;
  grid-template-columns: minmax(0, 1fr) auto;
  gap: 4px;
  width: 100%;
}

.path-faults {
  grid-column: 1 / -1;
}
</style>
