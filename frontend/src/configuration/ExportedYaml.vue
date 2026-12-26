<script setup lang="ts">
// The configuration in force as the text of a factory.yaml, to read, copy or download.
import { type ComputedRef, type EmitFn, type Ref, computed, onMounted, ref } from "vue";
import { fetchExportedFloorConfiguration } from "../api/exportedFloorConfiguration";
import { errorMessage } from "../errorMessage";
import { hasUnsavedChanges } from "./editedConfiguration";

interface ExportedYamlEvents {
  close: [];
}
const emit: EmitFn<ExportedYamlEvents> = defineEmits<ExportedYamlEvents>();

const yamlText: Ref<string | null> = ref(null);
const exportProblem: Ref<string | null> = ref(null);
const downloadAddress: ComputedRef<string> = computed((): string => `data:text/yaml;charset=utf-8,${encodeURIComponent(yamlText.value ?? "")}`);

async function loadYaml(): Promise<void> {
  try {
    yamlText.value = await fetchExportedFloorConfiguration();
  } catch (error) {
    console.error("Exporting the configuration failed:", error);
    exportProblem.value = errorMessage(error);
  }
}

onMounted(loadYaml);
</script>

<template>
  <section class="card" aria-label="factory.yaml">
    <div class="export-heading">
      <a v-if="yamlText !== null" :href="downloadAddress" download="factory.yaml">Download factory.yaml</a>
      <span v-if="hasUnsavedChanges" class="hint">Without the changes not saved.</span>
      <button type="button" class="icon" aria-label="Close the export" @click="emit('close')">×</button>
    </div>
    <p v-if="exportProblem" class="problem" role="alert">{{ exportProblem }}</p>
    <pre v-if="yamlText !== null">{{ yamlText }}</pre>
  </section>
</template>

<style scoped>
.export-heading {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 4px 14px;
}

.export-heading .icon {
  margin-left: auto;
}

a {
  font-size: 14px;
  color: var(--selection);
}

pre {
  max-height: 60vh;
  margin: 0;
  overflow: auto;
  font-size: 12px;
  line-height: 1.5;
  color: var(--text-soft);
}
</style>
