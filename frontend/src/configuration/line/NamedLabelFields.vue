<script setup lang="ts">
// The fields of an exit or of a parked tank: its name, and the GitLab label its work items carry.
import type { WrittenExit } from "../../api/generated/WrittenExit";
import type { WrittenParkedTank } from "../../api/generated/WrittenParkedTank";
import TextField from "../field/TextField.vue";
import type { Place } from "../place/place";

defineProps<{ namedLabel: WrittenExit | WrittenParkedTank; place: Place }>();
</script>

<template>
  <div class="field-row">
    <TextField v-model="namedLabel.name" label="Name" :place="[...place, 'name']" />
    <TextField v-model="namedLabel.label" label="GitLab label" :place="[...place, 'label']" />
  </div>
</template>
