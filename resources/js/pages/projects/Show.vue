<script setup lang="ts">
import AppBadge from '@/components/ui/AppBadge.vue';
import ColorDot from '@/components/dictionary/ColorDot.vue';
import TaskList from '@/components/task/TaskList.vue';
import TaskListHeading from '@/components/task/TaskListHeading.vue';
import type { Project } from '@/types/dictionary';
import type { TaskGroup } from '@/types/task';

defineProps<{ project: Project; groups: TaskGroup[] }>();
</script>

<template>
  <TaskListHeading :title="project.name" :groups="groups">
    <template #before><ColorDot :color="project.color" class="size-3.5" /></template>
    <AppBadge v-if="project.archived_at" size="sm">Archived</AppBadge>
  </TaskListHeading>
  <TaskList :groups="groups" />
</template>
