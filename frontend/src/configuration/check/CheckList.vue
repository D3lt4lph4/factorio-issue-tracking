<script setup lang="ts">
// The checks: requirements on the work items of every line or of one.
import { type ComputedRef, computed } from "vue";
import type { WrittenFloorConfiguration } from "../../api/generated/WrittenFloorConfiguration";
import { keyedLines, type KeyedLine } from "../factory/factoryLines";
import ChoiceField from "../field/ChoiceField.vue";
import type { FieldChoice } from "../field/fieldChoice";
import TextField from "../field/TextField.vue";
import PartList from "../list/PartList.vue";
import { shownLineName } from "../line/shownLineName";

interface CheckListProps {
  writtenFloorConfiguration: WrittenFloorConfiguration;
}
const props: Readonly<CheckListProps> = defineProps<CheckListProps>();

const EVERY_LINE: string = "all";

const scopeFieldChoices: ComputedRef<FieldChoice[]> = computed((): FieldChoice[] => [
  { writtenValue: EVERY_LINE, label: "Every line" },
  ...keyedLines(props.writtenFloorConfiguration).map(({ lineKey, writtenLine }: KeyedLine): FieldChoice => ({ writtenValue: lineKey, label: shownLineName({ lineKey, writtenLine }) })),
]);
</script>

<template>
  <PartList
    v-slot="{ part, partPlace }"
    v-model="writtenFloorConfiguration.checks"
    class="card"
    title="Checks"
    hint="A work item gets a warning when neither its title nor its description matches the pattern."
    part-noun="check"
    :new-part="() => ({ name: '', applies_to: EVERY_LINE, pattern: '' })"
    :place="['checks']"
  >
    <div class="field-row">
      <TextField v-model="part.name" label="Name" :place="[...partPlace, 'name']" />
      <ChoiceField v-model="part.applies_to" label="Applies to" :field-choices="scopeFieldChoices" :place="[...partPlace, 'applies_to']" />
      <TextField v-model="part.pattern" label="Pattern" placeholder="TASK-\d+" :place="[...partPlace, 'pattern']" />
    </div>
  </PartList>
</template>
