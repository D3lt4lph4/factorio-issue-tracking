<script setup lang="ts">
// The page: the floor, what filters it above, and the panel of what is selected beside it; or, in its place, the configuration.
// It wires state to components; it must not hold canvas or drawing code.
import { type ComputedRef, computed, onMounted } from "vue";
import type { FeatureProgress } from "../api/generated/FeatureProgress";
import ClientFilter from "../client/ClientFilter.vue";
import { selectedClient } from "../client/selectedClient";
import ConfigurationPage from "../configuration/ConfigurationPage.vue";
import { closeConfiguration, configurationIsOpened, openConfiguration } from "../configuration/openedConfiguration";
import FeatureCards from "../feature/FeatureCards.vue";
import { openWorkItemCountWithoutFeature } from "../feature/featureCounts";
import { selectedFeature } from "../feature/selectedFeature";
import type { FeatureChoice, WorkItemFilters } from "../floor/dimming";
import FactoryFloor from "../floor/FactoryFloor.vue";
import { FeatureChoiceKind } from "../floor/FeatureChoiceKind";
import FloorLegend from "../floor/FloorLegend.vue";
import { filterName, openWorkItemCounts } from "../floor/filteredCounts";
import { FloorHitKind } from "../floor/layout/FloorHitKind";
import { openSummary } from "../floor/openSummary";
import type { FloorHit } from "../floor/layout/hitTest";
import { configurationIsFaulty, loadedFloorConfiguration, loadedFloorLayout, loadedFloorSnapshot, loadError, loadFloor, reloadFloorSnapshot } from "../floor/loadedFloor";
import { selectedSilo } from "../silo/selectedSilo";
import SiloPanel from "../silo/SiloPanel.vue";
import { selectedStation } from "../station/selectedStation";
import StationPanel from "../station/StationPanel.vue";
import { selectedStorage } from "../storage/selectedStorage";
import StoragePanel from "../storage/StoragePanel.vue";
import { selectedStray } from "../stray/selectedStray";
import StrayPanel from "../stray/StrayPanel.vue";
import SyncControl from "../sync/SyncControl.vue";
import { selectedTeamMember } from "../team/selectedTeamMember";
import TeamFilter from "../team/TeamFilter.vue";

const workItemFilters: ComputedRef<WorkItemFilters> = computed((): WorkItemFilters => ({ featureChoice: selectedFeature.value, teamMember: selectedTeamMember.value, clientChoice: selectedClient.value }));

const releasedWorkItemCount: ComputedRef<number | null> = computed((): number | null => {
  const featureChoice: FeatureChoice | null = selectedFeature.value;
  if (featureChoice === null || featureChoice.kind === FeatureChoiceKind.None) {
    return null;
  }
  const featureProgress: FeatureProgress | undefined = loadedFloorSnapshot.value?.feature_progresses.find((candidate: FeatureProgress): boolean => candidate.feature_id === featureChoice.featureId);
  return featureProgress ? featureProgress.released_work_item_count : null;
});

const floorSelection: ComputedRef<FloorHit | null> = computed((): FloorHit | null => {
  if (selectedStation.value) {
    return { kind: FloorHitKind.Station, ...selectedStation.value };
  }
  if (selectedStorage.value) {
    return { kind: FloorHitKind.Storage, lineKey: selectedStorage.value.lineKey };
  }
  if (selectedSilo.value) {
    return { kind: FloorHitKind.Silo, lineKey: selectedSilo.value.lineKey };
  }
  return selectedStray.value;
});

function select(tappedTarget: FloorHit | null): void {
  selectedStation.value =
    tappedTarget?.kind === FloorHitKind.Station
      ? { lineKey: tappedTarget.lineKey, stepLabel: tappedTarget.stepLabel, workItemId: tappedTarget.workItemId }
      : null;
  selectedStorage.value = tappedTarget?.kind === FloorHitKind.Storage ? { lineKey: tappedTarget.lineKey } : null;
  selectedSilo.value = tappedTarget?.kind === FloorHitKind.Silo ? { lineKey: tappedTarget.lineKey } : null;
  selectedStray.value = tappedTarget?.kind === FloorHitKind.Spill || tappedTarget?.kind === FloorHitKind.Parked || tappedTarget?.kind === FloorHitKind.Ore ? tappedTarget : null;
}

async function loadFloorOrOpenConfiguration(): Promise<void> {
  await loadFloor();
  if (configurationIsFaulty.value) {
    await openConfiguration();
  }
}

/** Draws the floor of the configuration just saved; what was selected or filtered by may no longer be on it. */
async function loadFloorOfSavedConfiguration(): Promise<void> {
  select(null);
  selectedClient.value = null;
  await loadFloor();
}

onMounted(loadFloorOrOpenConfiguration);

if (import.meta.env.DEV) {
  // For the screenshot script: reload the snapshot as after a sync, to watch items travel.
  (window as unknown as { issueFactoryReload?: () => Promise<void> }).issueFactoryReload = reloadFloorSnapshot;
}
</script>

<template>
  <ConfigurationPage v-if="configurationIsOpened" :has-floor-behind="loadedFloorLayout !== null" @close="closeConfiguration" @saved="loadFloorOfSavedConfiguration" />
  <div v-else-if="loadedFloorConfiguration && loadedFloorSnapshot && loadedFloorLayout" class="page" :class="{ 'with-panel': floorSelection }">
    <header class="controls">
      <FeatureCards
        class="features"
        :floor-configuration="loadedFloorConfiguration"
        :feature-progresses="loadedFloorSnapshot.feature_progresses"
        :open-work-item-count-without-feature="openWorkItemCountWithoutFeature(loadedFloorSnapshot)"
      />
      <div class="tools">
        <ClientFilter v-if="loadedFloorConfiguration.clients.length > 0" :clients="loadedFloorConfiguration.clients" />
        <TeamFilter :floor-snapshot="loadedFloorSnapshot" />
        <SyncControl @synced="reloadFloorSnapshot" />
        <button type="button" class="configuration-opener" @click="openConfiguration">Configuration</button>
      </div>
    </header>
    <p v-if="loadError" class="reload-error" role="alert">The floor could not be reloaded: {{ loadError }}</p>
    <div class="legend-row">
      <FloorLegend class="legend" />
      <p class="open-summary">{{ openSummary(openWorkItemCounts(loadedFloorSnapshot, workItemFilters), filterName(loadedFloorSnapshot, loadedFloorConfiguration.clients, workItemFilters)) }}</p>
    </div>
    <main class="workspace">
      <FactoryFloor
        class="floor"
        :floor-configuration="loadedFloorConfiguration"
        :floor-snapshot="loadedFloorSnapshot"
        :floor-layout="loadedFloorLayout"
        :floor-selection="floorSelection"
        :work-item-filters="workItemFilters"
        :released-work-item-count="releasedWorkItemCount"
        @select="select"
      />
      <StationPanel
        v-if="selectedStation"
        class="panel"
        :floor-configuration="loadedFloorConfiguration"
        :floor-snapshot="loadedFloorSnapshot"
        :station-selection="selectedStation"
        :work-item-filters="workItemFilters"
        @close="selectedStation = null"
      />
      <StoragePanel
        v-else-if="selectedStorage"
        class="panel"
        :floor-configuration="loadedFloorConfiguration"
        :floor-snapshot="loadedFloorSnapshot"
        :storage-selection="selectedStorage"
        :work-item-filters="workItemFilters"
        @close="selectedStorage = null"
      />
      <SiloPanel
        v-else-if="selectedSilo"
        class="panel"
        :floor-configuration="loadedFloorConfiguration"
        :floor-snapshot="loadedFloorSnapshot"
        :silo-selection="selectedSilo"
        @close="selectedSilo = null"
      />
      <StrayPanel
        v-else-if="selectedStray"
        class="panel"
        :floor-configuration="loadedFloorConfiguration"
        :work-item-filters="workItemFilters"
        :floor-snapshot="loadedFloorSnapshot"
        :stray-selection="selectedStray"
        @close="selectedStray = null"
      />
    </main>
  </div>
  <div v-else-if="loadError" class="notice" role="alert">
    <p>The back end cannot be reached or answered with an error: {{ loadError }}</p>
    <button type="button" @click="loadFloorOrOpenConfiguration">Try again</button>
  </div>
  <p v-else class="notice">Loading the floor…</p>
</template>

<style scoped>
.page {
  height: 100dvh;
  display: flex;
  flex-direction: column;
  gap: 8px;
  padding: 10px 12px 0;
  box-sizing: border-box;
}

.controls {
  display: flex;
  gap: 12px;
  align-items: stretch;
}

.features {
  flex: 1;
  min-width: 0;
}

.tools {
  flex: none;
  display: flex;
  align-items: flex-end;
  gap: 12px;
}

.configuration-opener {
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

.legend-row {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: space-between;
  gap: 4px 16px;
}

.open-summary {
  margin: 0;
  font-size: 13px;
  color: var(--text-soft);
  font-variant-numeric: tabular-nums;
}

.reload-error {
  margin: 0;
  font-size: 13px;
  color: #ffb3a6;
}

.workspace {
  flex: 1;
  min-height: 0;
  display: grid;
  grid-template-columns: 1fr;
  margin: 0 -12px;
  border-top: 1px solid var(--border);
}

.with-panel .workspace {
  grid-template-columns: 1fr minmax(320px, 400px);
}

.notice {
  margin: 24px;
}

.notice button {
  min-height: 40px;
  padding: 0 16px;
  border-radius: 8px;
  border: 1px solid var(--border);
  background: var(--surface);
  color: var(--text);
  font: inherit;
  cursor: pointer;
}

@media (max-width: 760px) {
  .page {
    padding: 8px 8px 0;
    gap: 6px;
  }

  .controls {
    flex-direction: column;
    gap: 6px;
  }

  .tools {
    flex-wrap: wrap;
    gap: 6px 12px;
  }

  .workspace {
    margin: 0 -8px;
  }

  .with-panel .workspace {
    grid-template-columns: 1fr;
    grid-template-rows: minmax(0, 1fr) minmax(0, 1.1fr);
  }

  .panel {
    border-left: none;
    border-top: 1px solid var(--border);
  }
}
</style>
