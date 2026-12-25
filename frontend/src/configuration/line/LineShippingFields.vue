<script setup lang="ts">
// What carries away the finished work items of a line that ends, and the group a column is drawn with.
import type { WrittenFloorConfiguration } from "../../api/generated/WrittenFloorConfiguration";
import type { WrittenLine } from "../../api/generated/WrittenLine";
import ChoiceField from "../field/ChoiceField.vue";
import TextField from "../field/TextField.vue";
import type { Place } from "../place/place";
import { showsGroup, showsVehicle, shownVehicle, vehicleFieldChoices, vehicleHint } from "./lineShipping";

defineProps<{ writtenFloorConfiguration: WrittenFloorConfiguration; writtenLine: WrittenLine; linePlace: Place }>();
</script>

<template>
  <ChoiceField
    v-if="showsVehicle(writtenLine)"
    :model-value="shownVehicle(writtenLine)"
    label="Ships by"
    :hint="vehicleHint(writtenFloorConfiguration, writtenLine)"
    :field-choices="vehicleFieldChoices(writtenFloorConfiguration, writtenLine)"
    :place="[...linePlace, 'ships_by']"
    @update:model-value="writtenLine.ships_by = $event"
  />
  <TextField
    v-if="showsGroup(writtenFloorConfiguration, writtenLine)"
    v-model="writtenLine.group"
    label="Group"
    optional
    hint="Neighbouring lines naming the same group are drawn together in a frame."
    :place="[...linePlace, 'group']"
  />
</template>
