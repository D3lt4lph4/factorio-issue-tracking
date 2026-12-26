<script setup lang="ts">
// Which work items a line takes among those carrying its labels.
import { type ComputedRef, computed } from "vue";
import type { WrittenClient } from "../../api/generated/WrittenClient";
import type { WrittenLine } from "../../api/generated/WrittenLine";
import type { WrittenLineOnly } from "../../api/generated/WrittenLineOnly";
import ChoiceField from "../field/ChoiceField.vue";
import type { FieldChoice } from "../field/fieldChoice";
import YesNoField from "../field/YesNoField.vue";
import type { Place } from "../place/place";
import PlaceFaults from "../place/PlaceFaults.vue";
import { changedLineRestriction } from "./lineRestriction";
import { shownClientName } from "../client/shownClientName";

interface LineRestrictionFieldsProps {
  writtenLine: WrittenLine;
  writtenClients: Record<string, WrittenClient>;
  restrictionPlace: Place;
}
const props: Readonly<LineRestrictionFieldsProps> = defineProps<LineRestrictionFieldsProps>();

const CREATION_FIELD_CHOICES: FieldChoice[] = [
  { writtenValue: undefined, label: "Any way" },
  { writtenValue: "true", label: "Only by e-mail" },
  { writtenValue: "false", label: "Never by e-mail" },
];

const clientFieldChoices: ComputedRef<FieldChoice[]> = computed(() => [
  { writtenValue: undefined, label: "Any" },
  ...Object.entries(props.writtenClients).map(([clientKey, writtenClient]: [string, WrittenClient]) => ({ writtenValue: clientKey, label: shownClientName(clientKey, writtenClient) })),
]);

function restrict(writtenLineOnlyChange: Partial<WrittenLineOnly>): void {
  props.writtenLine.only = changedLineRestriction(props.writtenLine.only, writtenLineOnlyChange);
}
</script>

<template>
  <ChoiceField
    label="Only for the client"
    :model-value="writtenLine.only?.client"
    :field-choices="clientFieldChoices"
    :place="[...restrictionPlace, 'client']"
    @update:model-value="restrict({ client: $event })"
  />
  <ChoiceField
    label="Work items created"
    :model-value="writtenLine.only?.by_email?.toString()"
    :field-choices="CREATION_FIELD_CHOICES"
    :place="[...restrictionPlace, 'by_email']"
    @update:model-value="restrict({ by_email: $event === undefined ? undefined : $event === 'true' })"
  />
  <YesNoField
    class="no-other-category"
    label="Only without the category of another line"
    :model-value="writtenLine.only?.no_other_category ?? false"
    @update:model-value="restrict({ no_other_category: $event })"
  />
  <PlaceFaults :place="restrictionPlace" />
</template>

<style scoped>
.no-other-category {
  margin-top: 19px;
}

@media (max-width: 760px) {
  .no-other-category {
    margin-top: 0;
  }
}
</style>
