<script setup lang="ts">
// The fields of one step.
import type { WrittenStep } from "../../api/generated/WrittenStep";
import NumberField from "../field/NumberField.vue";
import TextField from "../field/TextField.vue";
import type { Place } from "../place/place";
import StepRequirementsField from "./StepRequirementsField.vue";

defineProps<{ writtenStep: WrittenStep; stepPlace: Place }>();
</script>

<template>
  <div class="step">
    <TextField v-model="writtenStep.name" class="name" label="Name" :place="[...stepPlace, 'name']" />
    <TextField v-model="writtenStep.label" class="gitlab-label" label="GitLab label" :place="[...stepPlace, 'label']" />
    <NumberField v-model="writtenStep.place_count" label="Places" :place="[...stepPlace, 'place_count']" />
    <NumberField v-model="writtenStep.expected_days" label="Expected days" :place="[...stepPlace, 'expected_days']" />
    <StepRequirementsField v-model="writtenStep.requires" class="requirements" :place="[...stepPlace, 'requires']" />
  </div>
</template>

<style scoped>
.step {
  display: grid;
  grid-template-columns: minmax(0, 3fr) minmax(0, 4fr) 90px 100px auto;
  gap: 4px 8px;
  align-items: start;
}

/* The columns of the numbers are too narrow for a sentence: it runs under the next one, unless that one has a fault too. */
@media (min-width: 761px) {
  .step > :deep(.faulty:not(:has(+ .faulty)) > .fault) {
    min-width: 280px;
  }
}

@media (max-width: 760px) {
  .step {
    grid-template-columns: minmax(0, 1fr) minmax(0, 1fr);
    gap: 8px;
  }

  .name,
  .gitlab-label,
  .requirements {
    grid-column: 1 / -1;
  }
}
</style>
