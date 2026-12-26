<script setup lang="ts">
// The factory the ore is shown in, or none.
import { type ComputedRef, computed } from "vue";
import type { WrittenFloorConfiguration } from "../../api/generated/WrittenFloorConfiguration";
import ChoiceField from "../field/ChoiceField.vue";
import type { FieldChoice } from "../field/fieldChoice";
import type { WrittenFactory } from "../../api/generated/WrittenFactory";

interface OreFieldProps {
  writtenFloorConfiguration: WrittenFloorConfiguration;
}
const props: Readonly<OreFieldProps> = defineProps<OreFieldProps>();

const factoryFieldChoices: ComputedRef<FieldChoice[]> = computed((): FieldChoice[] => [
  { writtenValue: undefined, label: "Not shown" },
  ...props.writtenFloorConfiguration.factories.map(({ name }: WrittenFactory): FieldChoice => ({ writtenValue: name.trim(), label: name })),
]);

function takeOreFactory(factoryName: string | undefined): void {
  props.writtenFloorConfiguration.ore = factoryName === undefined ? undefined : { factory: factoryName };
}
</script>

<template>
  <ChoiceField
    label="Ore in the factory"
    hint="The open work items on no line."
    :model-value="writtenFloorConfiguration.ore?.factory.trim()"
    :field-choices="factoryFieldChoices"
    :place="['ore', 'factory']"
    @update:model-value="takeOreFactory"
  />
</template>
