<script setup lang="ts">
// The team member filter: everyone, or one of the assignees and reviewers seen on the floor.
import { type ComputedRef, type WritableComputedRef, computed } from "vue";
import type { FloorSnapshot } from "../api/generated/FloorSnapshot";
import { selectedTeamMember } from "./selectedTeamMember";
import { teamMembers } from "./teamMembers";

interface TeamFilterProps {
  floorSnapshot: FloorSnapshot;
}
const props: Readonly<TeamFilterProps> = defineProps<TeamFilterProps>();
const members: ComputedRef<string[]> = computed((): string[] => teamMembers(props.floorSnapshot));

const teamMemberOptionValue: WritableComputedRef<string> = computed({
  get: (): string => selectedTeamMember.value ?? "",
  set: (optionValue: string): void => {
    selectedTeamMember.value = optionValue === "" ? null : optionValue;
  },
});
</script>

<template>
  <label class="filter">
    <span>Team member</span>
    <select v-model="teamMemberOptionValue">
      <option value="">Everyone</option>
      <option v-for="member in members" :key="member" :value="member">{{ member }}</option>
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
