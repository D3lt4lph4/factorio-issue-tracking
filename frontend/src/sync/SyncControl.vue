<script setup lang="ts">
// The sync button with the time of the last successful sync, or the back end's message when a run cannot start or failed. Emits `synced` when a run finishes well.
// It can be pressed while a run is noted as running: only the back end knows whether that run was interrupted, and then starts another.
import { type ComputedRef, type EmitFn, computed, onBeforeUnmount, onMounted } from "vue";
import { SyncRunState } from "../api/servedList/SyncRunState";
import { lastSucceededAt, latestSyncRun, loadLatestRun, startRun, stopFollowing, syncProblem } from "./syncRun";

interface SyncControlEvents {
  synced: [];
}
const emit: EmitFn<SyncControlEvents> = defineEmits<SyncControlEvents>();

const running: ComputedRef<boolean> = computed((): boolean => latestSyncRun.value?.state === SyncRunState.Running);
const syncedAt: ComputedRef<string | null> = computed((): string | null =>
  lastSucceededAt.value
    ? new Intl.DateTimeFormat(undefined, { dateStyle: "medium", timeStyle: "short" }).format(new Date(lastSucceededAt.value))
    : null,
);

onMounted((): Promise<void> => loadLatestRun((): void => emit("synced")));
onBeforeUnmount(stopFollowing);
</script>

<template>
  <div class="sync">
    <button type="button" @click="startRun(() => emit('synced'))">
      {{ running ? "Syncing…" : "Sync" }}
    </button>
    <p v-if="syncProblem" class="problem" role="alert">{{ syncProblem }}</p>
    <p v-else-if="syncedAt" class="when">Synced {{ syncedAt }}</p>
  </div>
</template>

<style scoped>
.sync {
  display: flex;
  align-items: center;
  gap: 10px;
  min-width: 0;
}

button {
  flex: none;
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

p {
  margin: 0;
  font-size: 12px;
  line-height: 1.35;
}

.when {
  color: var(--muted);
}

.problem {
  color: #ffb3a6;
  max-width: 34ch;
}
</style>
