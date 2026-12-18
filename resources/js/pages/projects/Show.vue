<script setup lang="ts">
import AppBadge from '@/components/ui/AppBadge.vue';
import ColorDot from '@/components/dictionary/ColorDot.vue';
import PageHeading from '@/components/layout/PageHeading.vue';
import TaskList from '@/components/task/TaskList.vue';
import type { Project } from '@/types/dictionary';
import type { TaskGroup } from '@/types/task';
import IconFolder from '~icons/carbon/folder';

defineProps<{ project: Project; groups: TaskGroup[] }>();
</script>

<template>
  <PageHeading :title="project.name">
    <template #before><ColorDot :color="project.color" class="size-3.5" /></template>
    <AppBadge v-if="project.archived_at" size="sm">Archived</AppBadge>
  </PageHeading>
  <TaskList :groups="groups" :empty-icon="IconFolder" empty-text="Tasks you add to this project will show up here." />
</template>
