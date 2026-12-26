<script setup lang="ts">
// One factory: its name, its zone, the way its lines flow, and its lines.
import { type ComputedRef, computed } from "vue";
import type { WrittenFactory } from "../../api/generated/WrittenFactory";
import type { WrittenFloorConfiguration } from "../../api/generated/WrittenFloorConfiguration";
import { FactoryFlow } from "../../api/servedList/FactoryFlow";
import { editedWrittenFloorConfiguration } from "../editedConfiguration";
import ChoiceField from "../field/ChoiceField.vue";
import type { FieldChoice } from "../field/fieldChoice";
import TextField from "../field/TextField.vue";
import KeyField from "../key/KeyField.vue";
import { KeyPrefix } from "../key/KeyPrefix";
import { factoryNameRefusal } from "../key/keyRefusal";
import { clearRefusedKeysFromFieldsOfSection } from "../key/refusedKeysLeftInFields";
import { unusedKey } from "../key/unusedKey";
import LineList from "../line/LineList.vue";
import { newLine } from "../line/newLine";
import { type Place, placeElementId } from "../place/place";
import PlaceFaults from "../place/PlaceFaults.vue";
import { showPlace } from "../place/showPlace";
import { type KeyedLine, factoryLines } from "./factoryLines";
import { withRenamedFactory } from "./renamedFactory";

interface FactoryEditorProps {
  writtenFloorConfiguration: WrittenFloorConfiguration;
  factoryIndex: number;
  writtenFactory: WrittenFactory;
}
const props: Readonly<FactoryEditorProps> = defineProps<FactoryEditorProps>();

const FLOW_FIELD_CHOICES: FieldChoice[] = [
  { writtenValue: undefined, label: "Right" },
  { writtenValue: FactoryFlow.Down, label: "Down" },
  { writtenValue: FactoryFlow.Up, label: "Up" },
];

const factoryPlace: ComputedRef<Place> = computed((): (string | number)[] => ["factories", props.factoryIndex]);
const keyedLinesOfFactory: ComputedRef<KeyedLine[]> = computed((): KeyedLine[] => factoryLines(props.writtenFloorConfiguration, props.writtenFactory.name));
const otherFactoryNames: ComputedRef<string[]> = computed((): string[] => props.writtenFloorConfiguration.factories.filter((_: WrittenFactory, index: number): boolean => index !== props.factoryIndex).map(({ name }: WrittenFactory): string => name));

function renameFactory(newName: string): void {
  editedWrittenFloorConfiguration.value = withRenamedFactory(props.writtenFloorConfiguration, { factoryIndex: props.factoryIndex, newName });
}

/** Its lines stay, shown as standing in no factory until each is given another. */
function removeFactory(): void {
  clearRefusedKeysFromFieldsOfSection("factories");
  props.writtenFloorConfiguration.factories.splice(props.factoryIndex, 1);
}

async function addLine(): Promise<void> {
  const lineKey: string = unusedKey(KeyPrefix.Line, Object.keys(props.writtenFloorConfiguration.lines));
  props.writtenFloorConfiguration.lines[lineKey] = newLine(props.writtenFactory.name);
  await showPlace(["lines", lineKey]);
}
</script>

<template>
  <section :id="placeElementId(factoryPlace)" class="card">
    <div class="factory-heading">
      <KeyField
        class="factory-name"
        label="Factory"
        :current-key="writtenFactory.name"
        :place="[...factoryPlace, 'name']"
        :refusal-message-of="(typedName) => factoryNameRefusal(typedName, otherFactoryNames)"
        @rename="renameFactory"
      />
      <TextField v-model="writtenFactory.zone" class="zone" label="Zone" placeholder="B2" :place="[...factoryPlace, 'zone']" />
      <!-- `right` is what is meant when nothing is written: shown as that. -->
      <ChoiceField
        :model-value="writtenFactory.flows === FactoryFlow.Right ? undefined : writtenFactory.flows"
        label="Flows"
        :field-choices="FLOW_FIELD_CHOICES"
        :place="[...factoryPlace, 'flows']"
        @update:model-value="writtenFactory.flows = $event"
      />
      <button type="button" class="icon" :aria-label="`Remove the factory ${writtenFactory.name}`" @click="removeFactory">×</button>
    </div>
    <PlaceFaults :place="factoryPlace" />
    <LineList :written-floor-configuration="writtenFloorConfiguration" :listed-keyed-lines="keyedLinesOfFactory" />
    <button type="button" class="add" @click="addLine">+ Add line</button>
  </section>
</template>

<style scoped>
.factory-heading {
  display: grid;
  grid-template-columns: minmax(0, 320px) minmax(0, 120px) minmax(0, 120px) 1fr;
  gap: 8px;
  align-items: start;
}

.factory-name :deep(input) {
  font-size: 17px;
  font-weight: 600;
}

.icon {
  justify-self: end;
  margin-top: 19px;
}

@media (max-width: 760px) {
  .factory-heading {
    grid-template-columns: minmax(0, 1fr) 60px 84px auto;
  }
}
</style>
