<script setup lang="ts">
// The client filter: every work item, those of any client, or those of one client of the configuration.
import { type WritableComputedRef, computed } from "vue";
import type { Client } from "../api/generated/Client";
import { ClientChoiceKind } from "../floor/ClientChoiceKind";
import { ANY_CLIENT_OPTION, clientChoiceOf, optionValueOf } from "./clientOption";
import { selectedClient } from "./selectedClient";

defineProps<{ clients: Client[] }>();

const clientOptionValue: WritableComputedRef<string> = computed({
  get: (): string => optionValueOf(selectedClient.value),
  set: (optionValue: string): void => {
    selectedClient.value = clientChoiceOf(optionValue);
  },
});
</script>

<template>
  <label class="filter">
    <span>Client</span>
    <select v-model="clientOptionValue">
      <option value="">Everything</option>
      <option :value="ANY_CLIENT_OPTION">Any client</option>
      <option v-for="client in clients" :key="client.key" :value="optionValueOf({ kind: ClientChoiceKind.One, key: client.key })">{{ client.name }}</option>
    </select>
  </label>
</template>

<style scoped>
.filter {
  display: flex;
  flex-direction: column;
  gap: 3px;
  min-width: 0;
  font-size: 12px;
  color: var(--muted);
}

select {
  min-height: 40px;
  padding: 0 10px;
  border-radius: 8px;
  border: 1px solid var(--border);
  background: var(--surface);
  color: var(--text);
  font: inherit;
  font-size: 15px;
}
@media (max-width: 760px) {
  .filter {
    flex-direction: row;
    align-items: center;
    gap: 8px;
  }
}
</style>
