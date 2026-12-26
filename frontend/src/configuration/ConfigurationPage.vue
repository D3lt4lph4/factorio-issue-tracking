<script setup lang="ts">
// The page where the configuration is edited, shown in place of the floor: the factories with their lines, then what is in no factory.
// It holds the look shared by its fields and buttons; it must not hold what a field does.
import { type ComputedRef, type EmitFn, type Ref, computed, nextTick, onBeforeUnmount, onMounted, ref } from "vue";
import CheckList from "./check/CheckList.vue";
import ClientList from "./client/ClientList.vue";
import ConfigurationBar from "./ConfigurationBar.vue";
import {
  configurationProblem,
  editedWrittenFloorConfiguration,
  hasUnsavedChanges,
  loadEditedConfiguration,
  saveEditedConfiguration,
  shownPlacedFaults,
  placedFaultsOfUnreadableDocument,
} from "./editedConfiguration";
import { emptyConfiguration } from "./emptyConfiguration";
import ExportedYaml from "./ExportedYaml.vue";
import FactoryEditor from "./factory/FactoryEditor.vue";
import { type KeyedLine, linesWithoutFactory } from "./factory/factoryLines";
import { newFactory } from "./factory/newFactory";
import FaultList from "./FaultList.vue";
import FeatureSourceFields from "./feature/FeatureSourceFields.vue";
import GitlabScopeFields from "./gitlab/GitlabScopeFields.vue";
import LineList from "./line/LineList.vue";
import LineOrder from "./line/LineOrder.vue";
import { identityOf } from "./list/identityOf";
import MainLabelPriorityList from "./mainLabelPriority/MainLabelPriorityList.vue";
import OreField from "./ore/OreField.vue";
import { placeElementId } from "./place/place";

defineProps<{ hasFloorBehind: boolean }>();

interface ConfigurationPageEvents {
  close: [];
  saved: [];
}
const emit: EmitFn<ConfigurationPageEvents> = defineEmits<ConfigurationPageEvents>();

const exportIsShown: Ref<boolean> = ref(false);
const pageElement: Ref<HTMLElement | null> = ref(null);
const keyedLinesOutsideFactories: ComputedRef<KeyedLine[]> = computed(() => (editedWrittenFloorConfiguration.value ? linesWithoutFactory(editedWrittenFloorConfiguration.value) : []));

async function save(): Promise<void> {
  const isInForce: boolean = await saveEditedConfiguration();
  if (isInForce) {
    emit("saved");
    return;
  }
  await nextTick();
  pageElement.value?.scrollTo({ top: 0 });
}

/** Reloading or closing the tab cannot be asked about in the page: the browser asks. */
function askBeforeUnload(beforeUnloadEvent: BeforeUnloadEvent): void {
  if (hasUnsavedChanges.value) {
    beforeUnloadEvent.preventDefault();
  }
}

onMounted(() => window.addEventListener("beforeunload", askBeforeUnload));
onBeforeUnmount(() => window.removeEventListener("beforeunload", askBeforeUnload));
</script>

<template>
  <div ref="pageElement" class="configuration">
    <main aria-label="Configuration">
      <ConfigurationBar :has-floor-behind="hasFloorBehind" @close="emit('close')" @export="exportIsShown = !exportIsShown" @save="save" />
      <p v-if="configurationProblem" class="problem" role="alert">{{ configurationProblem }}</p>
      <ExportedYaml v-if="exportIsShown" @close="exportIsShown = false" />
      <FaultList v-if="shownPlacedFaults.length > 0" :placed-faults="shownPlacedFaults" />

      <template v-if="editedWrittenFloorConfiguration">
        <div :id="placeElementId(['factories'])" class="factories">
          <FactoryEditor
            v-for="(writtenFactory, factoryIndex) in editedWrittenFloorConfiguration.factories"
            :key="identityOf(writtenFactory)"
            :written-floor-configuration="editedWrittenFloorConfiguration"
            :factory-index="factoryIndex"
            :written-factory="writtenFactory"
          />
          <button type="button" class="add" @click="editedWrittenFloorConfiguration.factories.push(newFactory(editedWrittenFloorConfiguration.factories))">+ Add factory</button>
        </div>
        <section v-if="keyedLinesOutsideFactories.length > 0" class="card">
          <h2>Lines in no factory</h2>
          <LineList :written-floor-configuration="editedWrittenFloorConfiguration" :listed-keyed-lines="keyedLinesOutsideFactories" />
        </section>
        <LineOrder v-if="editedWrittenFloorConfiguration.factories.length > 1" :written-floor-configuration="editedWrittenFloorConfiguration" />
        <MainLabelPriorityList :written-floor-configuration="editedWrittenFloorConfiguration" />
        <ClientList :written-floor-configuration="editedWrittenFloorConfiguration" />
        <CheckList :written-floor-configuration="editedWrittenFloorConfiguration" />
        <section class="card">
          <div class="field-row">
            <GitlabScopeFields :written-gitlab-scope="editedWrittenFloorConfiguration.gitlab" />
            <FeatureSourceFields :written-feature-source="editedWrittenFloorConfiguration.features" />
            <OreField :written-floor-configuration="editedWrittenFloorConfiguration" />
          </div>
        </section>
      </template>

      <section v-else-if="placedFaultsOfUnreadableDocument.length > 0" class="card">
        <p>What is stored cannot be read as a configuration; Export still gives it.</p>
        <p v-for="placedFault in placedFaultsOfUnreadableDocument" :key="placedFault.message" class="problem">{{ placedFault.message }}</p>
        <button type="button" class="add" @click="editedWrittenFloorConfiguration = emptyConfiguration()">Start from an empty one</button>
      </section>
      <button v-else-if="configurationProblem" type="button" @click="loadEditedConfiguration">Try again</button>
      <p v-else>Loading the configuration…</p>
    </main>
  </div>
</template>

<style>
/* In `:where`, so that the look a component gives its own parts wins over this shared one. */
:where(.configuration) {
  --fault: #ffb3a6;
  /* The labels hidden from sight stay inside, instead of making the document taller. */
  position: relative;
  height: 100dvh;
  overflow-y: auto;
  scroll-padding-top: 70px;

  main {
    display: flex;
    flex-direction: column;
    gap: 14px;
    max-width: 1080px;
    margin: 0 auto;
    padding: 0 16px 60px;
  }

  .factories,
  .card {
    display: flex;
    flex-direction: column;
    gap: 12px;
  }

  .card {
    padding: 14px;
    border: 1px solid var(--border);
    border-radius: 10px;
    background: var(--surface);
  }

  h2,
  section.card > h3 {
    margin: 0;
    font-size: 16px;
    font-weight: 600;
  }

  h3 {
    margin: 0;
    font-size: 14px;
    font-weight: 600;
  }

  p {
    margin: 0;
  }

  .hint {
    font-size: 13px;
    line-height: 1.4;
    color: var(--muted);
  }

  .problem {
    font-size: 14px;
    color: var(--fault);
    overflow-wrap: anywhere;
  }

  .field-row {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(150px, 1fr));
    gap: 10px;
    align-items: start;
  }

  input:not([type="checkbox"]),
  select {
    box-sizing: border-box;
    width: 100%;
    min-width: 0;
    height: 40px;
    padding: 0 10px;
    border-radius: 8px;
    border: 1px solid var(--border);
    background: var(--page);
    color: var(--text);
    font: inherit;
    font-size: 15px;
  }

  .faulty > input,
  .faulty > select {
    border-color: var(--fault);
  }

  ::placeholder {
    color: var(--muted);
    opacity: 0.7;
  }

  button {
    min-height: 40px;
    padding: 0 16px;
    border-radius: 8px;
    border: 1px solid var(--border);
    background: var(--surface);
    color: var(--text);
    font: inherit;
    font-size: 14px;
    font-weight: 600;
    cursor: pointer;
  }

  button:disabled {
    cursor: default;
    opacity: 0.4;
  }

  .add {
    align-self: flex-start;
    border-style: dashed;
    font-weight: 400;
    background: transparent;
  }

  .icon {
    width: 40px;
    height: 40px;
    padding: 0;
    border: none;
    background: transparent;
    font-size: 18px;
    font-weight: 400;
  }
}

@media (max-width: 760px) {
  :where(.configuration) {
    main {
      padding: 0 8px 60px;
    }

    .card {
      padding: 12px 10px;
    }

    .field-row {
      grid-template-columns: minmax(0, 1fr);
    }

    /* Below 16 px, a phone zooms in on the field that is tapped. */
    input:not([type="checkbox"]),
    select {
      font-size: 16px;
    }
  }
}
</style>
