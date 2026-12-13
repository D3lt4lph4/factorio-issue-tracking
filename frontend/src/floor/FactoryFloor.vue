<script setup lang="ts">
// The factory floor on a canvas: mounts the drawn scene, feeds it the layout, the selection and the dimming, and reports taps.
// It must not fetch data or draw anything itself (drawing is in scene/, positions in layout/).
import { computed, nextTick, onBeforeUnmount, onMounted, ref, watch } from "vue";
import type { Factory } from "../api/generated/Factory";
import type { FloorSnapshot } from "../api/generated/FloorSnapshot";
import type { StationSelection } from "../station/selectedStation";
import { type ItemFilters, matchesFilters } from "./dimming";
import { layoutFloor } from "./layout/floorLayout";
import type { FloorHit } from "./layout/hitTest";
import { FloorScene } from "./scene/FloorScene";

const props = defineProps<{
  factory: Factory;
  snapshot: FloorSnapshot;
  selection: StationSelection | null;
  filters: ItemFilters;
  /** Shown on the released chest instead of the floor's total, for example the selected feature's. */
  releasedCount: number | null;
}>();

const emit = defineEmits<{ select: [hit: FloorHit | null] }>();

const host = ref<HTMLDivElement | null>(null);
const failure = ref<string | null>(null);
const rendered = ref(false);
let scene: FloorScene | null = null;
let unmounted = false;

const layout = computed(() => layoutFloor(props.factory, props.snapshot));

const stations = computed(() =>
  layout.value.stations.map((station) => ({
    lineKey: station.lineKey,
    stepLabel: station.step.label,
    name: `${station.lineName} ${station.step.name}`,
  })),
);

function nextFrame(): Promise<void> {
  return new Promise((resolve) => requestAnimationFrame(() => resolve()));
}

function applyFilters(): void {
  scene?.setDimming((item) => !matchesFilters(item, props.filters));
}

onMounted(async () => {
  if (!host.value) {
    return;
  }
  try {
    const created = await FloorScene.create(host.value, (hit) => emit("select", hit));
    if (unmounted) {
      created.destroy();
      return;
    }
    scene = created;
  } catch (caught) {
    failure.value = `The floor cannot be drawn in this browser: ${caught instanceof Error ? caught.message : String(caught)}`;
    return;
  }
  scene.show(layout.value);
  scene.setSelection(props.selection);
  applyFilters();
  scene.setReleasedCount(props.releasedCount);
  if (import.meta.env.DEV) {
    const view = window as unknown as { issueFactoryFloor?: Pick<FloorScene, "stationScreenCentre"> };
    view.issueFactoryFloor = { stationScreenCentre: (lineKey, stepLabel) => scene?.stationScreenCentre(lineKey, stepLabel) ?? null };
  }
  await nextFrame();
  await nextFrame();
  rendered.value = true;
});

onBeforeUnmount(() => {
  unmounted = true;
  scene?.destroy();
  scene = null;
});

watch(layout, (next) => scene?.show(next));
watch(() => props.filters, applyFilters, { deep: true });
watch(
  () => props.releasedCount,
  (count) => scene?.setReleasedCount(count),
);
watch(
  () => props.selection,
  async (selection, previous) => {
    scene?.setSelection(selection);
    const moved = selection && (selection.lineKey !== previous?.lineKey || selection.stepLabel !== previous?.stepLabel);
    if (selection && moved) {
      // The station panel may have just opened and shrunk the floor: wait for the new size before panning.
      await nextTick();
      await nextFrame();
      await nextFrame();
      scene?.revealStation(selection.lineKey, selection.stepLabel);
    }
  },
);
</script>

<template>
  <div class="floor">
    <div ref="host" class="canvas-host" :data-rendered="rendered ? 'true' : undefined" />
    <p v-if="failure" class="failure" role="alert">{{ failure }}</p>
    <button v-else type="button" class="fit" @click="scene?.fitAll()">Fit all</button>
    <ul class="station-list">
      <li v-for="station in stations" :key="`${station.lineKey}/${station.stepLabel}`">
        <button
          type="button"
          :aria-pressed="selection?.lineKey === station.lineKey && selection?.stepLabel === station.stepLabel"
          @click="emit('select', { lineKey: station.lineKey, stepLabel: station.stepLabel, workItemId: null })"
        >
          {{ station.name }}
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

.fit {
  position: absolute;
  top: 10px;
  right: 10px;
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
