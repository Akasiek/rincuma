<script setup lang="ts">
import ColorDot from '@/components/dictionary/ColorDot.vue';
import TaskList from '@/components/task/TaskList.vue';
import TaskListHeading from '@/components/task/TaskListHeading.vue';
import type { Tag } from '@/types/dictionary';
import type { TaskGroup } from '@/types/task';

defineProps<{ tag: Tag; groups: TaskGroup[] }>();
</script>

<template>
  <TaskListHeading :title="tag.name" :groups="groups">
    <template #before><ColorDot :color="tag.color" class="size-3.5" /></template>
  </TaskListHeading>
  <TaskList :groups="groups" />
</template>
