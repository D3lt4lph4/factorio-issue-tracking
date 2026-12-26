<script setup lang="ts">
// The order of the lines of all factories together. Within a factory it is changed there too; between two factories, only here.
import { type ComputedRef, computed } from "vue";
import type { WrittenFloorConfiguration } from "../../api/generated/WrittenFloorConfiguration";
import { type KeyedLine, keyedLines } from "../factory/factoryLines";
import { withMovedKey } from "../key/movedKey";
import { identityOf } from "../list/identityOf";
import PartControls from "../list/PartControls.vue";
import { shownLineName } from "./shownLineName";

interface LineOrderProps {
  writtenFloorConfiguration: WrittenFloorConfiguration;
}
const props: Readonly<LineOrderProps> = defineProps<LineOrderProps>();

const orderedKeyedLines: ComputedRef<KeyedLine[]> = computed(() => keyedLines(props.writtenFloorConfiguration));

function moveLine(movedKey: string, neighbourIndex: number): void {
  const neighbourKey: string = orderedKeyedLines.value[neighbourIndex]!.lineKey;
  props.writtenFloorConfiguration.lines = withMovedKey(props.writtenFloorConfiguration.lines, { movedKey, neighbourKey });
}
</script>

<template>
  <section class="card">
    <h2>Order of all lines</h2>
    <p class="hint">A work item that two lines could take goes to the first.</p>
    <ol>
      <li v-for="({ lineKey, writtenLine }, lineIndex) in orderedKeyedLines" :key="identityOf(writtenLine)">
        <span class="line-name">{{ shownLineName({ lineKey, writtenLine }) }}</span>
        <span class="factory-name">{{ writtenLine.factory }}</span>
        <PartControls
          :part-name="writtenLine.name"
          :can-move-up="lineIndex > 0"
          :can-move-down="lineIndex < orderedKeyedLines.length - 1"
          @move-up="moveLine(lineKey, lineIndex - 1)"
          @move-down="moveLine(lineKey, lineIndex + 1)"
        />
      </li>
    </ol>
  </section>
</template>

<style scoped>
ol {
  margin: 0;
  padding: 0;
  list-style: none;
}

li {
  display: flex;
  align-items: center;
  gap: 8px;
  max-width: 520px;
}

.line-name {
  font-size: 14px;
}

.factory-name {
  flex: 1;
  font-size: 13px;
  color: var(--muted);
}
</style>
