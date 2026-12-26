<script setup lang="ts">
// What the colours and the mark of a work item on the floor mean; the colours come from the scene's palette.
import { AgeTone } from "../api/servedList/AgeTone";
import { cssColour, workItemColour, toneColour } from "./scene/floorPalette";

/** A colour of the work items on the floor, and what it means. */
interface ToneMeaning {
  colour: string;
  text: string;
}

const toneMeanings: ToneMeaning[] = [
  { colour: cssColour(toneColour[AgeTone.Within]), text: "Within expected time" },
  { colour: cssColour(toneColour[AgeTone.UpToTwice]), text: "Up to twice that" },
  { colour: cssColour(toneColour[AgeTone.Beyond]), text: "Beyond" },
];
const warningColour: string = cssColour(workItemColour.warning);
</script>

<template>
  <ul class="legend">
    <li v-for="toneMeaning in toneMeanings" :key="toneMeaning.text"><span class="swatch" :style="{ background: toneMeaning.colour }" />{{ toneMeaning.text }}</li>
    <li>
      <svg class="mark" viewBox="0 0 12 12" aria-hidden="true"><polygon points="6,1 11,10.5 1,10.5" :fill="warningColour" stroke="#1a1a1a" /></svg>
      Has warnings
    </li>
  </ul>
</template>

<style scoped>
.legend {
  display: flex;
  flex-wrap: wrap;
  gap: 4px 16px;
  margin: 0;
  padding: 0;
  list-style: none;
  font-size: 13px;
  color: var(--muted);
}

.legend li {
  display: inline-flex;
  align-items: center;
  gap: 6px;
}

.swatch {
  width: 12px;
  height: 12px;
  border-radius: 2px;
  box-shadow: 0 0 0 1px #f1f3f6;
}

.mark {
  width: 12px;
  height: 12px;
}

@media (max-width: 760px) {
  .legend {
    gap: 4px 10px;
    font-size: 12px;
  }
}
</style>
