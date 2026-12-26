<script setup lang="ts">
// The controls that stay in view while the page scrolls: back to the floor, export, save. Leaving with changes not saved asks first, here.
import { type EmitFn, type Ref, ref } from "vue";
import { editedWrittenFloorConfiguration, hasUnsavedChanges, isJustSaved, isSaving } from "./editedConfiguration";

interface ConfigurationBarProps {
  hasFloorBehind: boolean;
}
const props: Readonly<ConfigurationBarProps> = defineProps<ConfigurationBarProps>();

interface ConfigurationBarEvents {
  close: [];
  export: [];
  save: [];
}
const emit: EmitFn<ConfigurationBarEvents> = defineEmits<ConfigurationBarEvents>();

const isAskingToLeave: Ref<boolean> = ref(false);

function leave(): void {
  if (hasUnsavedChanges.value) {
    isAskingToLeave.value = true;
    return;
  }
  emit("close");
}
</script>

<template>
  <header class="bar">
    <template v-if="isAskingToLeave">
      <p class="message" role="alert">Your changes are not saved.</p>
      <button type="button" @click="emit('close')">Discard them</button>
      <button type="button" class="main-action" @click="isAskingToLeave = false">Keep editing</button>
    </template>
    <template v-else>
      <button v-if="props.hasFloorBehind" type="button" @click="leave">← Floor</button>
      <p class="message" role="status">{{ isJustSaved ? "Saved" : "" }}</p>
      <button type="button" @click="emit('export')">Export</button>
      <button v-if="editedWrittenFloorConfiguration" type="button" class="main-action" :disabled="!hasUnsavedChanges || isSaving" @click="emit('save')">
        {{ isSaving ? "Saving…" : "Save" }}
      </button>
    </template>
  </header>
</template>

<style scoped>
.bar {
  position: sticky;
  z-index: 1;
  top: 0;
  display: flex;
  align-items: center;
  gap: 8px;
  min-height: 40px;
  padding: 10px 0;
  background: var(--page);
}

.message {
  flex: 1;
  margin: 0;
  text-align: right;
  font-size: 14px;
  color: var(--text-soft);
}

.main-action:not(:disabled) {
  border-color: var(--selection);
  background: var(--selection);
  color: var(--page);
}
</style>
