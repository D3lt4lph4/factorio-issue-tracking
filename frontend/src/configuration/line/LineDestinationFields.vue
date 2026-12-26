<script setup lang="ts">
// Where the work items of a line go after its last step: the line it feeds, or the final state it ends at; exactly one of them.
import { type ComputedRef, computed } from "vue";
import type { WrittenFloorConfiguration } from "../../api/generated/WrittenFloorConfiguration";
import type { WrittenLine } from "../../api/generated/WrittenLine";
import ChoiceField from "../field/ChoiceField.vue";
import type { FieldChoice } from "../field/fieldChoice";
import TextField from "../field/TextField.vue";
import { changeFedLine, feedsFieldChoices } from "./lineDestination";

interface LineDestinationFieldsProps {
  writtenFloorConfiguration: WrittenFloorConfiguration;
  lineKey: string;
  writtenLine: WrittenLine;
}
const props: Readonly<LineDestinationFieldsProps> = defineProps<LineDestinationFieldsProps>();

const fieldChoices: ComputedRef<FieldChoice[]> = computed((): FieldChoice[] => feedsFieldChoices(props.writtenFloorConfiguration, { lineKey: props.lineKey, writtenLine: props.writtenLine }));
</script>

<template>
  <ChoiceField label="Feeds" :model-value="writtenLine.feeds" :field-choices="fieldChoices" :place="['lines', lineKey, 'feeds']" @update:model-value="changeFedLine(writtenLine, $event)" />
  <TextField
    v-if="writtenLine.feeds === undefined || writtenLine.ends_at !== undefined"
    v-model="writtenLine.ends_at"
    label="Ends at"
    placeholder="released"
    optional
    :place="['lines', lineKey, 'ends_at']"
  />
</template>
