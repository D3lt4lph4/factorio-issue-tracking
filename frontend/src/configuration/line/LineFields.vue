<script setup lang="ts">
// Every field of one line and its parts.
import { type ComputedRef, computed, nextTick } from "vue";
import type { WrittenFloorConfiguration } from "../../api/generated/WrittenFloorConfiguration";
import type { WrittenLine } from "../../api/generated/WrittenLine";
import { editedWrittenFloorConfiguration } from "../editedConfiguration";
import ChoiceField from "../field/ChoiceField.vue";
import type { FieldChoice } from "../field/fieldChoice";
import TextField from "../field/TextField.vue";
import KeyField from "../key/KeyField.vue";
import { keyRefusal } from "../key/keyRefusal";
import { clearRefusedKeyFromField } from "../key/refusedKeysLeftInFields";
import PartList from "../list/PartList.vue";
import { keyPlace } from "../place/place";
import { showPlace } from "../place/showPlace";
import LineDestinationFields from "./LineDestinationFields.vue";
import LineRestrictionFields from "./LineRestrictionFields.vue";
import LineShippingFields from "./LineShippingFields.vue";
import MainLabelField from "./MainLabelField.vue";
import NamedLabelFields from "./NamedLabelFields.vue";
import { newStep } from "./newLine";
import { openedLineKeys } from "./openedLineKeys";
import { withRenamedLine } from "./renamedLine";
import StepFields from "./StepFields.vue";
import StorageEditor from "./StorageEditor.vue";
import type { WrittenFactory } from "../../api/generated/WrittenFactory";

interface LineFieldsProps {
  writtenFloorConfiguration: WrittenFloorConfiguration;
  lineKey: string;
  writtenLine: WrittenLine;
}
const props: Readonly<LineFieldsProps> = defineProps<LineFieldsProps>();

const linePlace: ComputedRef<string[]> = computed((): string[] => ["lines", props.lineKey]);
const factoryFieldChoices: ComputedRef<FieldChoice[]> = computed((): FieldChoice[] => props.writtenFloorConfiguration.factories.map(({ name }: WrittenFactory): FieldChoice => ({ writtenValue: name.trim(), label: name })));
const otherLineKeys: ComputedRef<string[]> = computed((): string[] => Object.keys(props.writtenFloorConfiguration.lines).filter((lineKey: string): boolean => lineKey !== props.lineKey));

function renameLine(newKey: string): void {
  openedLineKeys.value.add(newKey);
  openedLineKeys.value.delete(props.lineKey);
  editedWrittenFloorConfiguration.value = withRenamedLine(props.writtenFloorConfiguration, { earlierKey: props.lineKey, newKey });
}

/** The line leaves the factory it is shown in: the view follows it. */
async function moveToFactory(factoryName: string | undefined): Promise<void> {
  const movedLinePlace: string[] = linePlace.value;
  props.writtenLine.factory = factoryName;
  await nextTick();
  await showPlace(movedLinePlace);
}

function removeLine(): void {
  clearRefusedKeyFromField(keyPlace(linePlace.value));
  openedLineKeys.value.delete(props.lineKey);
  delete props.writtenFloorConfiguration.lines[props.lineKey];
}
</script>

<template>
  <div class="line-fields">
    <div class="field-row">
      <TextField v-model="writtenLine.name" label="Name" :place="[...linePlace, 'name']" />
      <KeyField
        label="Key"
        hint="Names the line in messages and in factory.yaml."
        :current-key="lineKey"
        :place="keyPlace(linePlace)"
        :refusal-message-of="(typedKey) => keyRefusal(typedKey, otherLineKeys)"
        @rename="renameLine"
      />
      <ChoiceField label="Factory" :model-value="writtenLine.factory?.trim()" :field-choices="factoryFieldChoices" :place="[...linePlace, 'factory']" @update:model-value="moveToFactory" />
      <LineShippingFields :written-floor-configuration="writtenFloorConfiguration" :written-line="writtenLine" :line-place="linePlace" />
    </div>
    <div class="field-row">
      <MainLabelField :written-floor-configuration="writtenFloorConfiguration" :written-line="writtenLine" :place="[...linePlace, 'main_label']" />
      <LineRestrictionFields :written-line="writtenLine" :written-clients="writtenFloorConfiguration.clients" :restriction-place="[...linePlace, 'only']" />
    </div>
    <StorageEditor :written-line="writtenLine" :storage-place="[...linePlace, 'storage']" />
    <PartList v-slot="{ part, partPlace }" v-model="writtenLine.steps" title="Steps" part-noun="step" :new-part="newStep" :place="[...linePlace, 'steps']">
      <StepFields :written-step="part" :step-place="partPlace" />
    </PartList>
    <div class="field-row">
      <LineDestinationFields :written-floor-configuration="writtenFloorConfiguration" :line-key="lineKey" :written-line="writtenLine" />
    </div>
    <PartList
      v-slot="{ part, partPlace }"
      v-model="writtenLine.exits"
      title="Exits"
      part-noun="exit"
      :new-part="() => ({ name: '', label: '' })"
      :place="[...linePlace, 'exits']"
    >
      <NamedLabelFields :named-label="part" :place="partPlace" />
    </PartList>
    <PartList
      v-slot="{ part, partPlace }"
      v-model="writtenLine.parked_tanks"
      title="Parked tanks"
      part-noun="parked tank"
      :new-part="() => ({ name: '', label: '' })"
      :place="[...linePlace, 'parked_tanks']"
    >
      <NamedLabelFields :named-label="part" :place="partPlace" />
    </PartList>
    <button type="button" class="remove-line" @click="removeLine">Remove the line</button>
  </div>
</template>

<style scoped>
.line-fields {
  display: flex;
  flex-direction: column;
  gap: 18px;
  padding: 4px 12px 14px;
}

.remove-line {
  align-self: flex-start;
}
</style>
