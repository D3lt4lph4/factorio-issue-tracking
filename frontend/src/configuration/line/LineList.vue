<script setup lang="ts">
// Some lines of the configuration, in their order: moving one passes the line before or after it in this list.
import type { WrittenFloorConfiguration } from "../../api/generated/WrittenFloorConfiguration";
import type { KeyedLine } from "../factory/factoryLines";
import { withMovedKey } from "../key/movedKey";
import { identityOf } from "../list/identityOf";
import PartControls from "../list/PartControls.vue";
import LineEditor from "./LineEditor.vue";

interface LineListProps {
  writtenFloorConfiguration: WrittenFloorConfiguration;
  listedKeyedLines: KeyedLine[];
}
const props: Readonly<LineListProps> = defineProps<LineListProps>();

function moveLine(movedKey: string, neighbourIndex: number): void {
  const neighbourKey: string = props.listedKeyedLines[neighbourIndex]!.lineKey;
  props.writtenFloorConfiguration.lines = withMovedKey(props.writtenFloorConfiguration.lines, { movedKey, neighbourKey });
}
</script>

<template>
  <LineEditor
    v-for="({ lineKey, writtenLine }, listIndex) in listedKeyedLines"
    :key="identityOf(writtenLine)"
    :written-floor-configuration="writtenFloorConfiguration"
    :line-key="lineKey"
    :written-line="writtenLine"
  >
    <template v-if="listedKeyedLines.length > 1" #controls>
      <PartControls
        :part-name="writtenLine.name"
        :can-move-up="listIndex > 0"
        :can-move-down="listIndex < listedKeyedLines.length - 1"
        @move-up="moveLine(lineKey, listIndex - 1)"
        @move-down="moveLine(lineKey, listIndex + 1)"
      />
    </template>
  </LineEditor>
</template>
