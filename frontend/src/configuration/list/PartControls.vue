<script setup lang="ts">
// The controls that move one thing of a list and, when `removable`, take it out. Without a neighbour on a side, it cannot move there.
defineProps<{ partName: string; canMoveUp: boolean; canMoveDown: boolean; removable?: boolean }>();
const emit = defineEmits<{ moveUp: []; moveDown: []; remove: [] }>();
</script>

<template>
  <div class="part-controls">
    <button type="button" class="icon" :disabled="!canMoveUp" :aria-label="`Move ${partName} up`" @click="emit('moveUp')">↑</button>
    <button type="button" class="icon" :disabled="!canMoveDown" :aria-label="`Move ${partName} down`" @click="emit('moveDown')">↓</button>
    <button v-if="removable" type="button" class="icon" :aria-label="`Remove ${partName}`" @click="emit('remove')">×</button>
  </div>
</template>

<style scoped>
.part-controls {
  flex: none;
  display: flex;
}
</style>
