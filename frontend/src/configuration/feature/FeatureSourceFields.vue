<script setup lang="ts">
// How features are found in GitLab.
import type { WrittenFeatureSource } from "../../api/generated/WrittenFeatureSource";
import { FeatureSourceKind } from "../../api/servedList/FeatureSourceKind";
import ChoiceField from "../field/ChoiceField.vue";
import type { FieldChoice } from "../field/fieldChoice";
import TextField from "../field/TextField.vue";

interface FeatureSourceFieldsProps {
  writtenFeatureSource: WrittenFeatureSource;
}
const props: Readonly<FeatureSourceFieldsProps> = defineProps<FeatureSourceFieldsProps>();

const SOURCE_FIELD_CHOICES: FieldChoice[] = [
  { writtenValue: FeatureSourceKind.Epic, label: "Epics" },
  { writtenValue: FeatureSourceKind.Parent, label: "Parents of work items" },
  { writtenValue: FeatureSourceKind.LabelPrefix, label: "Labels starting with a prefix" },
];

function takeSource(chosenSource: string | undefined): void {
  props.writtenFeatureSource.source = chosenSource ?? "";
  if (chosenSource !== FeatureSourceKind.LabelPrefix) {
    props.writtenFeatureSource.label_prefix = undefined;
  }
}
</script>

<template>
  <ChoiceField label="Features are" :model-value="writtenFeatureSource.source" :field-choices="SOURCE_FIELD_CHOICES" :place="['features', 'source']" @update:model-value="takeSource" />
  <TextField
    v-if="writtenFeatureSource.source === FeatureSourceKind.LabelPrefix || writtenFeatureSource.label_prefix !== undefined"
    v-model="writtenFeatureSource.label_prefix"
    label="Prefix"
    placeholder="feature::"
    optional
    :place="['features', 'label_prefix']"
  />
</template>
