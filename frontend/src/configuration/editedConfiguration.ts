// The written configuration being edited, what is known to be wrong in it, and its saving. The fields of the page change it in place.
import { type ComputedRef, type Ref, type ShallowRef, computed, ref, shallowRef } from "vue";
import { ConfigurationSaveState } from "../api/ConfigurationSaveState";
import type { PlacedFault } from "../api/generated/PlacedFault";
import type { WrittenConfigurationInForce } from "../api/generated/WrittenConfigurationInForce";
import type { WrittenFloorConfiguration } from "../api/generated/WrittenFloorConfiguration";
import { type ConfigurationSaveOutcome, fetchWrittenFloorConfiguration, saveWrittenFloorConfiguration } from "../api/writtenFloorConfiguration";
import { errorMessage } from "../errorMessage";
import { configurationDocument, copiedConfiguration } from "./configurationDocument";
import { refusedKeysLeftInFields, type RefusedKey } from "./key/refusedKeysLeftInFields";
import { openedLineKeys } from "./line/openedLineKeys";
import { faultyLineKeys } from "./place/faultsAtPlace";
import { type FoundFaults, standingFaults } from "./place/standingFaults";
import { unreadableFieldFaults } from "./place/unreadableFieldFaults";

/** Null until loaded, and when what is stored no longer has the shape of a configuration. */
export const editedWrittenFloorConfiguration: Ref<WrittenFloorConfiguration | null> = ref(null);
/** As the back end last gave or took it. */
const storedWrittenFloorConfiguration: ShallowRef<WrittenFloorConfiguration | null> = shallowRef(null);
const foundFaults: ShallowRef<FoundFaults | null> = shallowRef(null);
/** Why what is stored cannot be edited at all. */
export const placedFaultsOfUnreadableDocument: ShallowRef<PlacedFault[]> = shallowRef([]);

export const isSaving: Ref<boolean> = ref(false);
const wasSaved: Ref<boolean> = ref(false);
/** Why the configuration could not be loaded or saved, when it is not for its faults. */
export const configurationProblem: Ref<string | null> = ref(null);

export const hasUnsavedChanges: ComputedRef<boolean> = computed(
  (): boolean => refusedKeysLeftInFields.value.length > 0 || configurationDocument(editedWrittenFloorConfiguration.value) !== configurationDocument(storedWrittenFloorConfiguration.value),
);

/** The last save went well and nothing was changed since. */
export const isJustSaved: ComputedRef<boolean> = computed((): boolean => wasSaved.value && !hasUnsavedChanges.value);

export const shownPlacedFaults: ComputedRef<PlacedFault[]> = computed((): PlacedFault[] => {
  const refusedKeyFaults: PlacedFault[] = refusedKeysLeftInFields.value.map(({ placedFault }: RefusedKey): PlacedFault => placedFault);
  if (foundFaults.value === null || editedWrittenFloorConfiguration.value === null) {
    return refusedKeyFaults;
  }
  return [...refusedKeyFaults, ...standingFaults(foundFaults.value, editedWrittenFloorConfiguration.value)];
});

/** Loads the configuration in force, forgetting every change not saved. */
export async function loadEditedConfiguration(): Promise<void> {
  forgetEditing();
  try {
    const { written_floor_configuration: writtenFloorConfiguration, placed_faults: placedFaults }: WrittenConfigurationInForce = await fetchWrittenFloorConfiguration();
    if (writtenFloorConfiguration === null) {
      placedFaultsOfUnreadableDocument.value = placedFaults;
      return;
    }
    storedWrittenFloorConfiguration.value = writtenFloorConfiguration;
    editedWrittenFloorConfiguration.value = copiedConfiguration(writtenFloorConfiguration);
    showFoundFaults([...placedFaults, ...unreadableFieldFaults(writtenFloorConfiguration)]);
  } catch (error) {
    console.error("Loading the written configuration failed:", error);
    configurationProblem.value = errorMessage(error);
  }
}

function forgetEditing(): void {
  editedWrittenFloorConfiguration.value = null;
  storedWrittenFloorConfiguration.value = null;
  foundFaults.value = null;
  placedFaultsOfUnreadableDocument.value = [];
  refusedKeysLeftInFields.value = [];
  openedLineKeys.value = new Set();
  wasSaved.value = false;
  configurationProblem.value = null;
}

/** Keeps the faults found in the configuration as it is now, and opens the lines that have one. */
function showFoundFaults(placedFaults: PlacedFault[]): void {
  if (editedWrittenFloorConfiguration.value === null) {
    return;
  }
  foundFaults.value = { placedFaults, checkedWrittenFloorConfiguration: copiedConfiguration(editedWrittenFloorConfiguration.value) };
  for (const lineKey of faultyLineKeys(shownPlacedFaults.value)) {
    openedLineKeys.value.add(lineKey);
  }
}

/** Sends the whole configuration. Returns whether it is now in force; when refused, its faults are shown and nothing typed is lost. */
export async function saveEditedConfiguration(): Promise<boolean> {
  if (editedWrittenFloorConfiguration.value === null) {
    return false;
  }
  configurationProblem.value = null;
  showFoundFaults(unreadableFieldFaults(editedWrittenFloorConfiguration.value));
  if (shownPlacedFaults.value.length > 0) {
    return false;
  }
  isSaving.value = true;
  try {
    return await sendConfiguration(copiedConfiguration(editedWrittenFloorConfiguration.value));
  } catch (error) {
    console.error("Saving the configuration failed:", error);
    configurationProblem.value = errorMessage(error);
    return false;
  } finally {
    isSaving.value = false;
  }
}

async function sendConfiguration(sentWrittenFloorConfiguration: WrittenFloorConfiguration): Promise<boolean> {
  const configurationSaveOutcome: ConfigurationSaveOutcome = await saveWrittenFloorConfiguration(sentWrittenFloorConfiguration);
  if (configurationSaveOutcome.state === ConfigurationSaveState.Refused) {
    showFoundFaults(configurationSaveOutcome.configurationRefusal.placed_faults);
    return false;
  }
  storedWrittenFloorConfiguration.value = sentWrittenFloorConfiguration;
  wasSaved.value = true;
  return true;
}
