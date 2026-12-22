<script setup lang="ts">
// The client filter: every work item, those of any client, or those of one client of the configuration.
import { computed } from "vue";
import type { Client } from "../api/generated/Client";
import { selectedClient } from "./selectedClient";

defineProps<{ clients: Client[] }>();

// The select holds a string: "" for every work item, "any" for any client, "one:<key>" for one client.
const choice = computed({
  get: () => {
    const chosen = selectedClient.value;
    return chosen === null ? "" : chosen.kind === "any" ? "any" : `one:${chosen.key}`;
  },
  set: (value: string) => {
    selectedClient.value = value === "" ? null : value === "any" ? { kind: "any" } : { kind: "one", key: value.slice("one:".length) };
  },
});
</script>

<template>
  <label class="filter">
    <span>Client</span>
    <select v-model="choice">
      <option value="">Everything</option>
      <option value="any">Any client</option>
      <option v-for="client in clients" :key="client.key" :value="`one:${client.key}`">{{ client.name }}</option>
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
