<script setup lang="ts">
// The root component. For now it lists each line with its steps in order; it must not hold canvas or drawing code.
import { onMounted, ref } from "vue";
import { fetchFactory } from "../api/factory";
import type { Factory } from "../api/generated/Factory";

const factory = ref<Factory | null>(null);
const error = ref<string | null>(null);

onMounted(async () => {
  try {
    factory.value = await fetchFactory();
  } catch (caught) {
    error.value = caught instanceof Error ? caught.message : String(caught);
  }
});
</script>

<template>
  <h1>Issue factory</h1>
  <p v-if="error" role="alert">
    The back end cannot be reached or answered with an error: {{ error }}
  </p>
  <p v-else-if="!factory">Loading...</p>
  <template v-else>
    <section v-for="line in factory.lines" :key="line.key">
      <h2>{{ line.name }}</h2>
      <ol>
        <li v-for="step in line.steps" :key="step.label">{{ step.name }}</li>
      </ol>
    </section>
  </template>
</template>
