<script setup lang="ts">
// The main label of a line. It is taken on leaving the field, not at each letter: the priority list follows it.
import type { WrittenFloorConfiguration } from "../../api/generated/WrittenFloorConfiguration";
import type { WrittenLine } from "../../api/generated/WrittenLine";
import FieldFrame from "../field/FieldFrame.vue";
import { renameMainLabel } from "../mainLabelPriority/renamedMainLabel";
import type { Place } from "../place/place";

interface MainLabelFieldProps {
  writtenFloorConfiguration: WrittenFloorConfiguration;
  writtenLine: WrittenLine;
  place: Place;
}
const props: Readonly<MainLabelFieldProps> = defineProps<MainLabelFieldProps>();

function takeMainLabel(changeEvent: Event): void {
  const newMainLabel: string = (changeEvent.target as HTMLInputElement).value.trim();
  renameMainLabel(props.writtenFloorConfiguration, { writtenLine: props.writtenLine, newMainLabel });
}
</script>

<template>
  <FieldFrame v-slot="{ controlId }" label="Main label" hint="The GitLab label that puts a work item on this line." :place="place">
    <input :id="controlId" type="text" autocapitalize="off" spellcheck="false" :value="writtenLine.main_label" @change="takeMainLabel" />
  </FieldFrame>
</template>
