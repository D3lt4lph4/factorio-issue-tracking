<script setup lang="ts">
// How features are found in GitLab.
import type { WrittenFeatureSource } from "../../api/generated/WrittenFeatureSource";
import ChoiceField from "../field/ChoiceField.vue";
import type { FieldChoice } from "../field/fieldChoice";
import TextField from "../field/TextField.vue";

interface FeatureSourceFieldsProps {
  writtenFeatureSource: WrittenFeatureSource;
}
const props: Readonly<FeatureSourceFieldsProps> = defineProps<FeatureSourceFieldsProps>();

const LABEL_PREFIX_SOURCE: string = "label_prefix";
const SOURCE_FIELD_CHOICES: FieldChoice[] = [
  { writtenValue: "epic", label: "Epics" },
  { writtenValue: "parent", label: "Parents of work items" },
  { writtenValue: LABEL_PREFIX_SOURCE, label: "Labels starting with a prefix" },
];

function takeSource(chosenSource: string | undefined): void {
  props.writtenFeatureSource.source = chosenSource ?? "";
  if (chosenSource !== LABEL_PREFIX_SOURCE) {
    props.writtenFeatureSource.prefix = undefined;
  }
}
</script>

<template>
  <ChoiceField label="Features are" :model-value="writtenFeatureSource.source" :field-choices="SOURCE_FIELD_CHOICES" :place="['features', 'source']" @update:model-value="takeSource" />
  <TextField
    v-if="writtenFeatureSource.source === LABEL_PREFIX_SOURCE || writtenFeatureSource.prefix !== undefined"
    v-model="writtenFeatureSource.prefix"
    label="Prefix"
    placeholder="feature::"
    optional
    :place="['features', 'prefix']"
  />
</template>
