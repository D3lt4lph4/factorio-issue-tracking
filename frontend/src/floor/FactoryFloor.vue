<script setup lang="ts">
// The factory floor on a canvas: mounts the drawn scene, feeds it the layout, the selection and the dimming, and reports taps.
// It decides which items travel when the floor is shown (travel/), from the previous and the new snapshot.
// It must not fetch data or draw anything itself (drawing is in scene/, positions in layout/).
import { computed, nextTick, onBeforeUnmount, onMounted, ref, watch } from "vue";
import type { Factory } from "../api/generated/Factory";
import type { FloorSnapshot } from "../api/generated/FloorSnapshot";
import { errorMessage } from "../errorMessage";
import { type ItemFilters, matchesFilters } from "./dimming";
import { loadedCount, matchedCount } from "./filteredCounts";
import { type FloorLayout, layoutFloor } from "./layout/floorLayout";
import { type FloorHit, targetKey } from "./layout/hitTest";
import { FloorScene } from "./scene/FloorScene";
import { arrivalTravels, reloadTravels } from "./travel/travelPlan";

const props = defineProps<{
  factory: Factory;
  snapshot: FloorSnapshot;
  selection: FloorHit | null;
  filters: ItemFilters;
  /** Shown on the silo instead of its rocket: what the selected feature released. */
  releasedCount: number | null;
}>();

const emit = defineEmits<{ select: [hit: FloorHit | null] }>();

const canvasHost = ref<HTMLDivElement | null>(null);
const failure = ref<string | null>(null);
const rendered = ref(false);
let floorScene: FloorScene | null = null;
let unmounted = false;

const floorLayout = computed(() => layoutFloor(props.factory, props.snapshot));
/** What the scene shows now, to tell which items travel when the next snapshot arrives. */
let drawnFloor: { snapshot: FloorSnapshot; layout: FloorLayout } | null = null;

function showLayout(layoutToDraw: FloorLayout): void {
  if (!floorScene) {
    return;
  }
  const floorToDraw = { snapshot: props.snapshot, layout: layoutToDraw };
  const travelPlan = drawnFloor
    ? reloadTravels(props.factory, drawnFloor, floorToDraw)
    : { travels: arrivalTravels(layoutToDraw), appear: [], vanish: [] };
  floorScene.show(layoutToDraw, travelPlan);
  drawnFloor = floorToDraw;
}

/** Everything that can be selected, for keyboard and screen reader access: storages, stations, silos, spilled items, parked tanks and ore patches. */
const targets = computed(() => [
  ...floorLayout.value.storages.map((storage) => ({
    hit: { kind: "storage", lineKey: storage.lineKey } as FloorHit,
    key: `${storage.lineKey}/storage`,
    name: `${storage.lineName} ${storage.storage.name}`,
  })),
  ...floorLayout.value.stations.map((station) => ({
    hit: { kind: "station", lineKey: station.lineKey, stepLabel: station.step.label, workItemId: null } as FloorHit,
    key: `${station.lineKey}/${station.step.label}`,
    name: `${station.lineName} ${station.step.name}`,
  })),
  ...floorLayout.value.silos.map((silo) => ({
    hit: { kind: "silo", lineKey: silo.lineKey } as FloorHit,
    key: `${silo.lineKey}/silo`,
    name: `${silo.lineKey} rocket silo`,
  })),
  ...floorLayout.value.spills.map((spill) => ({
    hit: { kind: "spill", lineKey: spill.lineKey } as FloorHit,
    key: `${spill.lineKey}/spill`,
    name: `${spill.lineName} spilled items`,
  })),
  ...floorLayout.value.parkedTanks.map((tank) => ({
    hit: { kind: "parked", lineKey: tank.lineKey, label: tank.label } as FloorHit,
    key: `${tank.lineKey}/parked/${tank.label}`,
    name: `${tank.lineName} ${tank.name}`,
  })),
  ...floorLayout.value.ores.map((ore) => ({
    hit: { kind: "ore", name: ore.patch.name } as FloorHit,
    key: `ore/${ore.patch.name}`,
    name: `Ore ${ore.patch.name}`,
  })),
]);

function sameTarget(a: FloorHit | null, b: FloorHit | null): boolean {
  return a !== null && b !== null && targetKey(a) === targetKey(b);
}

function nextFrame(): Promise<void> {
  return new Promise((resolve) => requestAnimationFrame(() => resolve()));
}

function applyFilters(): void {
  floorScene?.setDimming(
    (item) => !matchesFilters(item, props.filters),
    (items) => matchedCount(items, props.filters),
    (silo) => loadedCount(silo, props.filters),
  );
}

onMounted(async () => {
  if (!canvasHost.value) {
    return;
  }
  try {
    const createdFloorScene = await FloorScene.create(canvasHost.value, (hit) => emit("select", hit));
    if (unmounted) {
      createdFloorScene.destroy();
      return;
    }
    floorScene = createdFloorScene;
  } catch (error) {
    failure.value = `The floor cannot be drawn in this browser: ${errorMessage(error)}`;
    return;
  }
  showLayout(floorLayout.value);
  floorScene.setSelection(props.selection);
  applyFilters();
  floorScene.setReleasedCount(props.releasedCount);
  if (import.meta.env.DEV) {
    // For the screenshot script: where stations are, moving the view, and what the scene is doing.
    const windowForScreenshots = window as unknown as {
      issueFactoryFloor?: Pick<FloorScene, "stationScreenCentre" | "storageScreenCentre" | "lookAt" | "fitAll" | "fitFactory" | "stats">;
    };
    windowForScreenshots.issueFactoryFloor = {
      stationScreenCentre: (lineKey, stepLabel) => floorScene?.stationScreenCentre(lineKey, stepLabel) ?? null,
      storageScreenCentre: (lineKey) => floorScene?.storageScreenCentre(lineKey) ?? null,
      lookAt: (x, y, pixelsPerTile) => floorScene?.lookAt(x, y, pixelsPerTile),
      fitAll: () => floorScene?.fitAll(),
      fitFactory: (kind) => floorScene?.fitFactory(kind),
      stats: () => floorScene?.stats() ?? { detail: 0, travelling: false, workMs: 0, frames: 0, items: 0 },
    };
  }
  await nextFrame();
  await nextFrame();
  rendered.value = true;
});

onBeforeUnmount(() => {
  unmounted = true;
  floorScene?.destroy();
  floorScene = null;
});

watch(floorLayout, showLayout);
watch(() => props.filters, applyFilters, { deep: true });
watch(
  () => props.releasedCount,
  (count) => floorScene?.setReleasedCount(count),
);
watch(
  () => props.selection,
  async (selection, previous) => {
    floorScene?.setSelection(selection);
    if (selection && !sameTarget(selection, previous ?? null)) {
      // The panel may have just opened and shrunk the floor: wait for the new size before panning.
      await nextTick();
      await nextFrame();
      await nextFrame();
      floorScene?.reveal(selection);
    }
  },
);
</script>

<template>
  <div class="floor">
    <div ref="canvasHost" class="canvas-host" :data-rendered="rendered ? 'true' : undefined" />
    <p v-if="failure" class="failure" role="alert">{{ failure }}</p>
    <div v-else class="fits" role="group" aria-labelledby="go-to">
      <span id="go-to" class="go-to">Go to</span>
      <template v-if="floorLayout.factories.length > 1">
        <button v-for="factory in floorLayout.factories" :key="factory.kind" type="button" class="fit" @click="floorScene?.fitFactory(factory.kind)">
          {{ factory.name }}
        </button>
      </template>
      <button type="button" class="fit" @click="floorScene?.fitAll()">Whole floor</button>
    </div>
    <ul class="station-list">
      <li v-for="target in targets" :key="target.key">
        <button type="button" :aria-pressed="sameTarget(selection, target.hit)" @click="emit('select', target.hit)">
          {{ target.name }}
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
