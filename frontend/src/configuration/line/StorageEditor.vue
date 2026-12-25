<script setup lang="ts">
// The storage of a line, which may have none.
import type { WrittenLine } from "../../api/generated/WrittenLine";
import NumberField from "../field/NumberField.vue";
import TextField from "../field/TextField.vue";
import { type Place, placeElementId } from "../place/place";
import PlaceFaults from "../place/PlaceFaults.vue";

defineProps<{ writtenLine: WrittenLine; storagePlace: Place }>();
</script>

<template>
  <button v-if="!writtenLine.storage" type="button" class="add" @click="writtenLine.storage = { name: 'Backlog', label: '' }">+ Add a storage</button>
  <section v-else :id="placeElementId(storagePlace)">
    <h3>Storage</h3>
    <div class="storage">
      <div class="field-row">
        <TextField v-model="writtenLine.storage.name" label="Name" :place="[...storagePlace, 'name']" />
        <TextField v-model="writtenLine.storage.label" label="GitLab label" :place="[...storagePlace, 'label']" />
        <NumberField v-model="writtenLine.storage.capacity" label="Capacity" placeholder="No limit" optional :place="[...storagePlace, 'capacity']" />
        <TextField v-model="writtenLine.storage.priority_prefix" label="Priority prefix" placeholder="priority::" optional :place="[...storagePlace, 'priority_prefix']" />
      </div>
      <button type="button" class="icon" aria-label="Remove the storage" @click="writtenLine.storage = undefined">×</button>
    </div>
    <PlaceFaults :place="storagePlace" />
  </section>
</template>

<style scoped>
h3 {
  margin-bottom: 8px;
}

.storage {
  display: grid;
  grid-template-columns: minmax(0, 1fr) auto;
  gap: 8px;
}

.icon {
  align-self: start;
  margin-top: 19px;
}
</style>
