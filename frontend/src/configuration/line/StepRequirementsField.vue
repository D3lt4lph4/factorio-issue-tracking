<script setup lang="ts">
// What a work item must have to be in the step. A requirement that is written but unknown is shown too, to be taken out.
import { type ComputedRef, type ModelRef, computed } from "vue";
import { StepRequirement } from "../../api/servedList/StepRequirement";
import YesNoField from "../field/YesNoField.vue";
import { type Place, placeElementId } from "../place/place";
import PlaceFaults from "../place/PlaceFaults.vue";
import { withToggledRequirement } from "./toggledRequirement";

defineProps<{ place: Place }>();
const requirements: ModelRef<string[]> = defineModel<string[]>({ required: true });

const KNOWN_REQUIREMENTS: StepRequirement[] = [StepRequirement.MergeRequest, StepRequirement.Reviewer];
const REQUIREMENT_LABELS: Record<string, string> = { [StepRequirement.MergeRequest]: "Merge request", [StepRequirement.Reviewer]: "Reviewer" };

const shownRequirements: ComputedRef<string[]> = computed((): string[] => [...new Set<string>([...KNOWN_REQUIREMENTS, ...requirements.value])]);
</script>

<template>
  <div :id="placeElementId(place)" class="field" role="group" aria-label="Requires">
    <label>Requires</label>
    <div class="choices">
      <YesNoField
        v-for="requirement in shownRequirements"
        :key="requirement"
        :label="REQUIREMENT_LABELS[requirement] ?? `${requirement} (unknown)`"
        :model-value="requirements.includes(requirement)"
        @update:model-value="requirements = withToggledRequirement(requirements, requirement)"
      />
    </div>
    <PlaceFaults :place="place" />
    <PlaceFaults v-for="(_, requirementIndex) in requirements" :key="requirementIndex" :place="[...place, requirementIndex]" />
  </div>
</template>

<style scoped>
.field {
  display: flex;
  flex-direction: column;
  gap: 4px;
}

.field > label {
  font-size: 12px;
  color: var(--muted);
}

.choices {
  display: flex;
  flex-wrap: wrap;
  gap: 0 14px;
}
</style>
