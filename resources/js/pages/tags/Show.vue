<script setup lang="ts">
import ColorDot from '@/components/dictionary/ColorDot.vue';
import PageHeading from '@/components/layout/PageHeading.vue';
import TaskList from '@/components/task/TaskList.vue';
import type { Tag } from '@/types/dictionary';
import type { TaskGroup } from '@/types/task';

defineProps<{ tag: Tag; groups: TaskGroup[] }>();
</script>

<template>
  <PageHeading :title="tag.name">
    <template #before><ColorDot :color="tag.color" class="size-3.5" /></template>
  </PageHeading>
  <TaskList :groups="groups" />
</template>
