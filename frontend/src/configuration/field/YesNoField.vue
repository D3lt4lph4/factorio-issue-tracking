<script setup lang="ts">
// A yes or no.
import type { ModelRef } from "vue";

defineProps<{ label: string }>();
const isChosen: ModelRef<boolean> = defineModel<boolean>({ required: true });
</script>

<template>
  <label class="yes-no">
    <input v-model="isChosen" type="checkbox" />
    {{ label }}
  </label>
</template>

<style scoped>
.yes-no {
  display: flex;
  align-items: center;
  gap: 8px;
  min-height: 40px;
  font-size: 14px;
  cursor: pointer;
}

input {
  flex: none;
  width: 18px;
  height: 18px;
  margin: 0;
  accent-color: var(--selection);
}
</style>
