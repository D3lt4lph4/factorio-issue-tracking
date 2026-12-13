<script setup lang="ts">
// The page: feature cards, team filter and sync above the factory floor, the station or storage panel beside it (below it on a phone).
// It wires state to components; it must not hold canvas or drawing code.
import { computed, onMounted } from "vue";
import FeatureCards from "../feature/FeatureCards.vue";
import { selectedFeature } from "../feature/selectedFeature";
import type { ItemFilters } from "../floor/dimming";
import FactoryFloor from "../floor/FactoryFloor.vue";
import FloorLegend from "../floor/FloorLegend.vue";
import type { FloorHit } from "../floor/layout/hitTest";
import { loadedFactory, loadedSnapshot, loadError, loadFloor, reloadSnapshot } from "../floor/loadedFloor";
import { selectedStation } from "../station/selectedStation";
import StationPanel from "../station/StationPanel.vue";
import { selectedStorage } from "../storage/selectedStorage";
import StoragePanel from "../storage/StoragePanel.vue";
import SyncControl from "../sync/SyncControl.vue";
import { selectedTeamMember } from "../team/selectedTeamMember";
import TeamFilter from "../team/TeamFilter.vue";

const filters = computed<ItemFilters>(() => ({ featureId: selectedFeature.value, teamMember: selectedTeamMember.value }));

const releasedCount = computed(() => {
  const feature = loadedSnapshot.value?.features.find((candidate) => candidate.feature_id === selectedFeature.value);
  return feature ? feature.released : null;
});

const floorSelection = computed<FloorHit | null>(() => {
  if (selectedStation.value) {
    return { kind: "station", ...selectedStation.value };
  }
  return selectedStorage.value ? { kind: "storage", lineKey: selectedStorage.value.lineKey } : null;
});

function select(hit: FloorHit | null): void {
  selectedStation.value = hit?.kind === "station" ? { lineKey: hit.lineKey, stepLabel: hit.stepLabel, workItemId: hit.workItemId } : null;
  selectedStorage.value = hit?.kind === "storage" ? { lineKey: hit.lineKey } : null;
}

onMounted(loadFloor);

if (import.meta.env.DEV) {
  // For the screenshot script: reload the snapshot as after a sync, to watch items travel.
  (window as unknown as { issueFactoryReload?: () => Promise<void> }).issueFactoryReload = reloadSnapshot;
}
</script>

<template>
  <div v-if="loadedFactory && loadedSnapshot" class="page" :class="{ 'with-panel': floorSelection }">
    <header class="controls">
      <FeatureCards class="features" :factory="loadedFactory" :features="loadedSnapshot.features" />
      <div class="tools">
        <TeamFilter :snapshot="loadedSnapshot" />
        <SyncControl @synced="reloadSnapshot" />
      </div>
    </header>
    <p v-if="loadError" class="reload-error" role="alert">The floor could not be reloaded: {{ loadError }}</p>
    <FloorLegend class="legend" />
    <main class="workspace">
      <FactoryFloor
        class="floor"
        :factory="loadedFactory"
        :snapshot="loadedSnapshot"
        :selection="floorSelection"
        :filters="filters"
        :released-count="releasedCount"
        @select="select"
      />
      <StationPanel
        v-if="selectedStation"
        class="panel"
        :factory="loadedFactory"
        :snapshot="loadedSnapshot"
        :selection="selectedStation"
        :filters="filters"
        @close="selectedStation = null"
      />
      <StoragePanel
        v-else-if="selectedStorage"
        class="panel"
        :factory="loadedFactory"
        :snapshot="loadedSnapshot"
        :selection="selectedStorage"
        :filters="filters"
        @close="selectedStorage = null"
      />
    </main>
  </div>
  <div v-else-if="loadError" class="notice" role="alert">
    <p>The back end cannot be reached or answered with an error: {{ loadError }}</p>
    <button type="button" @click="loadFloor">Try again</button>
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
    justify-content: space-between;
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
