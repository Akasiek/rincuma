<script setup lang="ts">
import { computed } from 'vue';
import TaskList from '@/components/task/TaskList.vue';
import TaskListHeading from '@/components/task/TaskListHeading.vue';
import { builtInViews } from '@/lib/views';
import type { TaskGroup } from '@/types/task';

const props = defineProps<{ view: string; groups: TaskGroup[] }>();
const builtInView = computed(() => builtInViews.find((item) => item.value === props.view) ?? builtInViews[0]!);
</script>

<template>
  <TaskListHeading :title="builtInView.label" :groups="groups" />
  <TaskList :groups="groups" />
</template>
