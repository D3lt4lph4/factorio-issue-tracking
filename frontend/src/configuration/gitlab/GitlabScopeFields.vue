<script setup lang="ts">
// What is read from GitLab.
import type { WrittenGitlabScope } from "../../api/generated/WrittenGitlabScope";
import PathListField from "../field/PathListField.vue";

defineProps<{ writtenGitlabScope: WrittenGitlabScope }>();
</script>

<template>
  <PathListField v-model="writtenGitlabScope.groups" label="GitLab groups" hint="Read with their subgroups." :place="['gitlab', 'groups']" />
  <PathListField v-model="writtenGitlabScope.projects" label="Other GitLab projects" :place="['gitlab', 'projects']" />
</template>
