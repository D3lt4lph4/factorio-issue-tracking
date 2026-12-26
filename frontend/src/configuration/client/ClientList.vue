<script setup lang="ts">
// The clients a line can be only for, in the order in which a work item is given to one.
import { type ComputedRef, computed } from "vue";
import type { WrittenFloorConfiguration } from "../../api/generated/WrittenFloorConfiguration";
import { editedWrittenFloorConfiguration } from "../editedConfiguration";
import PathListField from "../field/PathListField.vue";
import TextField from "../field/TextField.vue";
import KeyField from "../key/KeyField.vue";
import { KeyPrefix } from "../key/KeyPrefix";
import { keyRefusal } from "../key/keyRefusal";
import { withMovedKey } from "../key/movedKey";
import { clearRefusedKeyFromField } from "../key/refusedKeysLeftInFields";
import { unusedKey } from "../key/unusedKey";
import { identityOf } from "../list/identityOf";
import PartControls from "../list/PartControls.vue";
import { keyPlace, placeElementId } from "../place/place";
import PlaceFaults from "../place/PlaceFaults.vue";
import { withRenamedClient } from "./renamedClient";
import { shownClientName } from "./shownClientName";

interface ClientListProps {
  writtenFloorConfiguration: WrittenFloorConfiguration;
}
const props: Readonly<ClientListProps> = defineProps<ClientListProps>();

const clientKeys: ComputedRef<string[]> = computed((): string[] => Object.keys(props.writtenFloorConfiguration.clients));

function refusalMessageOfClientKey(typedKey: string, earlierKey: string): string | null {
  const otherClientKeys: string[] = clientKeys.value.filter((clientKey: string): boolean => clientKey !== earlierKey);
  return keyRefusal(typedKey, otherClientKeys);
}

function addClient(): void {
  props.writtenFloorConfiguration.clients[unusedKey(KeyPrefix.Client, clientKeys.value)] = { name: "", projects: [] };
}

function moveClient(movedKey: string, neighbourIndex: number): void {
  props.writtenFloorConfiguration.clients = withMovedKey(props.writtenFloorConfiguration.clients, { movedKey, neighbourKey: clientKeys.value[neighbourIndex]! });
}

function removeClient(clientKey: string): void {
  clearRefusedKeyFromField(keyPlace(["clients", clientKey]));
  delete props.writtenFloorConfiguration.clients[clientKey];
}
</script>

<template>
  <section class="card">
    <template v-if="clientKeys.length > 0">
      <h2>Clients</h2>
      <p class="hint">A work item belongs to the first client whose label it carries, failing that to the first whose projects contain it.</p>
    </template>
    <div v-for="(writtenClient, clientKey, clientIndex) in writtenFloorConfiguration.clients" :id="placeElementId(['clients', clientKey])" :key="identityOf(writtenClient)" class="client">
      <div class="field-row">
        <TextField v-model="writtenClient.name" label="Name" :place="['clients', clientKey, 'name']" />
        <KeyField
          label="Key"
          :current-key="String(clientKey)"
          :place="keyPlace(['clients', clientKey])"
          :refusal-message-of="(typedKey) => refusalMessageOfClientKey(typedKey, String(clientKey))"
          @rename="(newKey) => (editedWrittenFloorConfiguration = withRenamedClient(writtenFloorConfiguration, { earlierKey: String(clientKey), newKey }))"
        />
        <TextField v-model="writtenClient.label" label="GitLab label" optional :place="['clients', clientKey, 'label']" />
        <PathListField v-model="writtenClient.projects" label="GitLab projects or groups" :place="['clients', clientKey, 'projects']" />
      </div>
      <PartControls
        :part-name="shownClientName(String(clientKey), writtenClient)"
        :can-move-up="clientIndex > 0"
        :can-move-down="clientIndex < clientKeys.length - 1"
        removable
        @move-up="moveClient(String(clientKey), clientIndex - 1)"
        @move-down="moveClient(String(clientKey), clientIndex + 1)"
        @remove="removeClient(String(clientKey))"
      />
      <PlaceFaults class="client-faults" :place="['clients', clientKey]" />
    </div>
    <button type="button" class="add" @click="addClient">+ Add client</button>
  </section>
</template>

<style scoped>
.client {
  display: grid;
  grid-template-columns: minmax(0, 1fr) auto;
  gap: 4px 8px;
  align-items: start;
}

.client + .client {
  padding-top: 12px;
  border-top: 1px solid var(--border);
}

.client-faults {
  grid-column: 1 / -1;
}

@media (min-width: 761px) {
  .client > .part-controls {
    margin-top: 19px;
  }

  .client > .field-row {
    grid-template-columns: repeat(3, minmax(0, 1fr)) minmax(0, 1.8fr);
  }
}

@media (max-width: 760px) {
  .client {
    grid-template-columns: minmax(0, 1fr);
  }

  .client > .field-row {
    grid-row: 2;
  }

  .client > .part-controls {
    justify-self: end;
    z-index: 1;
    margin-bottom: -24px;
  }
}
</style>
