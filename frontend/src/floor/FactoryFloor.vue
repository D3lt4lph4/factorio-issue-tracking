<script setup lang="ts">
// The floor on a canvas: mounts the drawn scene, feeds it the layout, the selection and the dimming, and reports taps.
// It decides which items travel when the floor is shown (travel/), from the previous and the new snapshot.
// It must not fetch data or draw anything itself (drawing is in scene/, positions in layout/).
import { type ComputedRef, type EmitFn, type Ref, computed, nextTick, onBeforeUnmount, onMounted, ref, watch } from "vue";
import type { FloorConfiguration } from "../api/generated/FloorConfiguration";
import type { FloorSnapshot } from "../api/generated/FloorSnapshot";
import { Shipping } from "../api/servedList/Shipping";
import { errorMessage } from "../errorMessage";
import { type WorkItemFilters, matchesFilters, type FilteredWorkItem } from "./dimming";
import { matchedLoadingWorkItemCount, matchedWorkItemCount } from "./filteredCounts";
import { FloorHitKind } from "./layout/FloorHitKind";
import type { FloorLayout } from "./layout/floorLayout";
import { type FloorHit, targetKey } from "./layout/hitTest";
import { FloorScene } from "./scene/FloorScene";
import { type FloorSnapshotWithLayout, type ReloadPlan, arrivalTravels, reloadTravels } from "./travel/travelPlan";
import type { StorageLayout, StationLayout, SiloLayout, SpillLayout, ParkedTankLayout } from "./layout/line/lineLayout";
import type { OreLayout } from "./layout/oreLayout";
import type { Silo } from "../api/generated/Silo";
import type { Point } from "./layout/geometry";

interface FactoryFloorProps {
  floorConfiguration: FloorConfiguration;
  floorSnapshot: FloorSnapshot;
  /** The layout of `floorSnapshot`. */
  floorLayout: FloorLayout;
  floorSelection: FloorHit | null;
  workItemFilters: WorkItemFilters;
  /** Shown on the silo instead of its rocket: what the selected feature released. */
  releasedWorkItemCount: number | null;
}
const props: Readonly<FactoryFloorProps> = defineProps<FactoryFloorProps>();

interface FactoryFloorEvents {
  select: [hit: FloorHit | null];
}
const emit: EmitFn<FactoryFloorEvents> = defineEmits<FactoryFloorEvents>();

const canvasHost: Ref<HTMLDivElement | null> = ref(null);
/** The row of "Go to" buttons over the top of the canvas. */
const goToButtons: Ref<HTMLDivElement | null> = ref(null);
const failure: Ref<string | null> = ref(null);
const rendered: Ref<boolean> = ref(false);
let floorScene: FloorScene | null = null;
let unmounted: boolean = false;

/** What the scene shows now, to tell which items travel when the next snapshot arrives. */
let drawnFloor: FloorSnapshotWithLayout | null = null;

function showLayout(floorLayoutToDraw: FloorLayout): void {
  if (!floorScene) {
    return;
  }
  const floorToDraw: FloorSnapshotWithLayout = { floorSnapshot: props.floorSnapshot, floorLayout: floorLayoutToDraw };
  const reloadPlan: ReloadPlan = drawnFloor
    ? reloadTravels(props.floorConfiguration, drawnFloor, floorToDraw)
    : { travels: arrivalTravels(floorLayoutToDraw), appearingWorkItemIds: [], vanishingWorkItemIds: [] };
  floorScene.show(floorLayoutToDraw, reloadPlan);
  drawnFloor = floorToDraw;
}

/** One thing of the floor that can be selected, with its name for a screen reader. */
interface FloorTarget {
  floorHit: FloorHit;
  key: string;
  name: string;
}

/** Everything that can be selected, for keyboard and screen reader access: storages, stations, silos, spilled items, parked tanks and ore patches. */
const floorTargets: ComputedRef<FloorTarget[]> = computed((): FloorTarget[] => [
  ...props.floorLayout.storages.map((storage: StorageLayout): FloorTarget => ({
    floorHit: { kind: FloorHitKind.Storage, lineKey: storage.lineKey } as FloorHit,
    key: `${storage.lineKey}/storage`,
    name: `${storage.lineName} ${storage.storageFloor.name}`,
  })),
  ...props.floorLayout.stations.map((station: StationLayout): FloorTarget => ({
    floorHit: { kind: FloorHitKind.Station, lineKey: station.lineKey, stepLabel: station.step.label, workItemId: null } as FloorHit,
    key: `${station.lineKey}/${station.step.label}`,
    name: `${station.lineName} ${station.step.name}`,
  })),
  ...props.floorLayout.silos.map((silo: SiloLayout): FloorTarget => ({
    floorHit: { kind: FloorHitKind.Silo, lineKey: silo.lineKey } as FloorHit,
    key: `${silo.lineKey}/silo`,
    name: `${silo.lineKey} ${silo.vehicle === Shipping.Train ? "train platform" : "rocket silo"}`,
  })),
  ...props.floorLayout.spills.map((spill: SpillLayout): FloorTarget => ({
    floorHit: { kind: FloorHitKind.Spill, lineKey: spill.lineKey } as FloorHit,
    key: `${spill.lineKey}/spill`,
    name: `${spill.lineName} spilled work items`,
  })),
  ...props.floorLayout.parkedTanks.map((parkedTank: ParkedTankLayout): FloorTarget => ({
    floorHit: { kind: FloorHitKind.Parked, lineKey: parkedTank.lineKey, label: parkedTank.label } as FloorHit,
    key: `${parkedTank.lineKey}/parked/${parkedTank.label}`,
    name: `${parkedTank.lineName} ${parkedTank.name}`,
  })),
  ...props.floorLayout.ores.map((ore: OreLayout): FloorTarget => ({
    floorHit: { kind: FloorHitKind.Ore, name: ore.patch.name } as FloorHit,
    key: `ore/${ore.patch.name}`,
    name: `Ore ${ore.patch.name}`,
  })),
]);

function sameTarget(floorHit: FloorHit | null, otherFloorHit: FloorHit | null): boolean {
  return floorHit !== null && otherFloorHit !== null && targetKey(floorHit) === targetKey(otherFloorHit);
}

function nextFrame(): Promise<void> {
  return new Promise((resolve: () => void): number => requestAnimationFrame((): void => resolve()));
}

function applyFilters(): void {
  floorScene?.setDimming(
    (filteredWorkItem: FilteredWorkItem): boolean => !matchesFilters(filteredWorkItem, props.workItemFilters),
    (filteredWorkItems: FilteredWorkItem[]): number | null => matchedWorkItemCount(filteredWorkItems, props.workItemFilters),
    (silo: Silo): number | null => matchedLoadingWorkItemCount(silo, props.workItemFilters),
  );
}

/** The window as the screenshot script finds it, while developing only. */
interface WindowForScreenshots {
  issueFactoryFloor?: Pick<FloorScene, "stationScreenCentre" | "storageScreenCentre" | "lookAt" | "glideViewToWholeFloor" | "glideViewToWholeFactory" | "stats">;
}

onMounted(async (): Promise<void> => {
  if (!canvasHost.value) {
    return;
  }
  try {
    const createdFloorScene: FloorScene = await FloorScene.create({
      host: canvasHost.value,
      onSelect: (floorHit: FloorHit | null): void => emit("select", floorHit),
      coveredTopHeight: (): number => (goToButtons.value ? goToButtons.value.offsetTop + goToButtons.value.offsetHeight : 0),
    });
    if (unmounted) {
      createdFloorScene.destroy();
      return;
    }
    floorScene = createdFloorScene;
  } catch (error) {
    failure.value = `The floor cannot be drawn in this browser: ${errorMessage(error)}`;
    return;
  }
  showLayout(props.floorLayout);
  floorScene.setSelection(props.floorSelection);
  applyFilters();
  floorScene.setReleasedWorkItemCount(props.releasedWorkItemCount);
  if (import.meta.env.DEV) {
    // For the screenshot script: where stations are, moving the view, and what the scene is doing.
    const windowForScreenshots: WindowForScreenshots = window as unknown as WindowForScreenshots;
    windowForScreenshots.issueFactoryFloor = {
      stationScreenCentre: (lineKey: string, stepLabel: string): Point | null => floorScene?.stationScreenCentre(lineKey, stepLabel) ?? null,
      storageScreenCentre: (lineKey: string): Point | null => floorScene?.storageScreenCentre(lineKey) ?? null,
      lookAt: (x: number, y: number, pixelsPerTile: number): void | undefined => floorScene?.lookAt(x, y, pixelsPerTile),
      glideViewToWholeFloor: (): void | undefined => floorScene?.glideViewToWholeFloor(),
      glideViewToWholeFactory: (factoryKey: string): void | undefined => floorScene?.glideViewToWholeFactory(factoryKey),
      stats: (): ReturnType<FloorScene["stats"]> => floorScene?.stats() ?? { detail: 0, travelling: false, workMs: 0, frames: 0, workItems: 0 },
    };
  }
  await nextFrame();
  await nextFrame();
  rendered.value = true;
});

onBeforeUnmount((): void => {
  unmounted = true;
  floorScene?.destroy();
  floorScene = null;
});

watch((): FloorLayout => props.floorLayout, showLayout);
watch((): WorkItemFilters => props.workItemFilters, applyFilters, { deep: true });
watch(
  (): number | null => props.releasedWorkItemCount,
  (releasedWorkItemCount: number | null): void => floorScene?.setReleasedWorkItemCount(releasedWorkItemCount),
);
watch(
  (): FloorHit | null => props.floorSelection,
  async (floorSelection: FloorHit | null, previousFloorSelection: FloorHit | null): Promise<void> => {
    floorScene?.setSelection(floorSelection);
    if (floorSelection && !sameTarget(floorSelection, previousFloorSelection ?? null)) {
      // The panel may have just opened and shrunk the floor: wait for the new size before panning.
      await nextTick();
      await nextFrame();
      await nextFrame();
      floorScene?.reveal(floorSelection);
    }
  },
);
</script>

<template>
  <div class="floor">
    <div ref="canvasHost" class="canvas-host" :data-rendered="rendered ? 'true' : undefined" />
    <p v-if="failure" class="failure" role="alert">{{ failure }}</p>
    <div v-else ref="goToButtons" class="fits" role="group" aria-labelledby="go-to">
      <span id="go-to" class="go-to">Go to</span>
      <template v-if="floorLayout.factories.length > 1">
        <button v-for="factoryLayout in floorLayout.factories" :key="factoryLayout.factoryKey" type="button" class="fit" @click="floorScene?.glideViewToWholeFactory(factoryLayout.factoryKey)">
          {{ factoryLayout.name }}
        </button>
      </template>
      <button type="button" class="fit" @click="floorScene?.glideViewToWholeFloor()">Whole floor</button>
    </div>
    <ul class="station-list">
      <li v-for="floorTarget in floorTargets" :key="floorTarget.key">
        <button type="button" :aria-pressed="sameTarget(floorSelection, floorTarget.floorHit)" @click="emit('select', floorTarget.floorHit)">
          {{ floorTarget.name }}
        </button>
      </li>
    </ul>
  </div>
</template>

<style scoped>
.floor {
  position: relative;
  min-height: 0;
  min-width: 0;
  overflow: hidden;
  background: #16191d;
}

.canvas-host {
  position: absolute;
  inset: 0;
}

.fits {
  position: absolute;
  top: 10px;
  right: 10px;
  left: 10px;
  display: flex;
  flex-wrap: wrap;
  justify-content: flex-end;
  align-items: center;
  gap: 8px;
  pointer-events: none;
}

.fit {
  pointer-events: auto;
  min-height: 40px;
  padding: 0 14px;
  border-radius: 8px;
  border: 1px solid var(--border);
  background: var(--surface);
  color: var(--text);
  font: inherit;
  font-size: 14px;
  cursor: pointer;
}

.go-to {
  padding: 4px 10px;
  border-radius: 8px;
  background: var(--surface);
  color: var(--text);
  font-size: 14px;
}

.failure {
  position: absolute;
  inset: 0;
  margin: 0;
  padding: 24px;
  color: var(--text);
}

/* Keyboard and screen reader access to the stations drawn on the canvas. */
.station-list {
  position: absolute;
  width: 1px;
  height: 1px;
  margin: 0;
  padding: 0;
  overflow: hidden;
  clip-path: inset(50%);
  white-space: nowrap;
}

.station-list:focus-within {
  width: auto;
  height: auto;
  clip-path: none;
  left: 10px;
  bottom: 10px;
  padding: 6px;
  list-style: none;
  background: var(--surface);
  border-radius: 8px;
}
</style>
