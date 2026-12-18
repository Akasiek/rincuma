<script setup lang="ts">
import { computed } from 'vue';
import PageHeading from '@/components/layout/PageHeading.vue';
import TaskList from '@/components/task/TaskList.vue';
import { builtInViews } from '@/lib/views';
import type { TaskGroup } from '@/types/task';

const props = defineProps<{ view: string; groups: TaskGroup[] }>();
const builtInView = computed(() => builtInViews.find((item) => item.value === props.view) ?? builtInViews[0]!);
const emptyTexts: Record<string, string> = {
  inbox: 'Tasks you add will show up here.',
  completed: 'Tasks you complete will show up here.',
};
const emptyText = computed(() => emptyTexts[props.view] ?? 'Tasks due in these days will show up here.');
</script>

<template>
  <PageHeading :title="builtInView.label" />
  <TaskList :groups="groups" :empty-icon="builtInView.icon" :empty-text="emptyText" />
</template>
