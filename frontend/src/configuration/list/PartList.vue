<script setup lang="ts" generic="Part extends { name: string }">
// The things of an ordered list (steps, exits, parked tanks, checks), each with its fields in the slot; one can be added, moved and removed.
import type { ModelRef } from "vue";
import { type Place, placeElementId } from "../place/place";
import PlaceFaults from "../place/PlaceFaults.vue";
import { identityOf } from "./identityOf";
import PartControls from "./PartControls.vue";
import { withMovedPart } from "./movedPart";

interface PartListProps {
  title: string;
  hint?: string;
  place: Place;
  partNoun: string;
  newPart: () => Part;
}
const props: Readonly<PartListProps> = defineProps<PartListProps>();
const parts: ModelRef<Part[]> = defineModel<Part[]>({ required: true });

function movePart(movedIndex: number, takenIndex: number): void {
  parts.value = withMovedPart(parts.value, { movedIndex, takenIndex });
}

/** While it has no name, its position in the list. */
function shownPartName(partName: string, partIndex: number): string {
  return partName === "" ? `${props.partNoun} ${partIndex + 1}` : partName;
}
</script>

<template>
  <section :id="placeElementId(place)" class="list">
    <template v-if="parts.length > 0">
      <h3>{{ title }}</h3>
      <p v-if="hint" class="hint">{{ hint }}</p>
    </template>
    <PlaceFaults :place="place" />
    <ol v-if="parts.length > 0">
      <li v-for="(part, partIndex) in parts" :id="placeElementId([...place, partIndex])" :key="identityOf(part)">
        <div class="part-fields">
          <slot :part="part" :part-place="[...place, partIndex]" />
        </div>
        <PartControls
          class="controls"
          :part-name="shownPartName(part.name, partIndex)"
          :can-move-up="partIndex > 0"
          :can-move-down="partIndex < parts.length - 1"
          removable
          @move-up="movePart(partIndex, partIndex - 1)"
          @move-down="movePart(partIndex, partIndex + 1)"
          @remove="parts.splice(partIndex, 1)"
        />
        <PlaceFaults class="part-faults" :place="[...place, partIndex]" />
      </li>
    </ol>
    <button type="button" class="add" @click="parts.push(props.newPart())">+ Add {{ partNoun }}</button>
  </section>
</template>

<style scoped>
.list {
  display: flex;
  flex-direction: column;
  align-parts: flex-start;
  gap: 8px;
}

ol {
  width: 100%;
  margin: 0;
  padding: 0;
  list-style: none;
}

li {
  display: grid;
  grid-template-columns: minmax(0, 1fr) auto;
  gap: 4px 8px;
  align-parts: end;
  padding: 4px 0;
}

.part-faults {
  grid-column: 1 / -1;
}

/* On a wide page the things of a list are the rows of a table: the labels of the first row are enough. */
@media (min-width: 761px) {
  li {
    align-parts: start;
  }

  li:first-child .controls {
    margin-top: 19px;
  }

  li:not(:first-child) :deep(.field > label) {
    position: absolute;
    width: 1px;
    height: 1px;
    overflow: hidden;
    clip-path: inset(50%);
  }
}

@media (max-width: 760px) {
  li {
    padding: 10px 0;
  }

  li:not(:first-child) {
    border-top: 1px solid var(--border);
  }

  /* On the line of the first label, which is short. */
  .controls {
    grid-row: 1;
    grid-column: 1 / -1;
    justify-self: end;
    z-index: 1;
    margin-bottom: -24px;
  }

  .part-fields {
    grid-row: 2;
    grid-column: 1 / -1;
  }
}
</style>
