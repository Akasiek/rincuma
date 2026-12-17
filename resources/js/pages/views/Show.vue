<script setup lang="ts">
import { computed } from 'vue';
import EmptyState from '@/components/ui/EmptyState.vue';
import PageHeading from '@/components/layout/PageHeading.vue';
import TaskList from '@/components/task/TaskList.vue';
import { builtInViews } from '@/lib/views';
import type { Task } from '@/types/task';

/** Only Inbox has `tasks` until #18 adds the other lists. */
const props = defineProps<{ view: string; tasks?: Task[] }>();
const builtInView = computed(() => builtInViews.find((item) => item.value === props.view) ?? builtInViews[0]!);
</script>

<template>
  <PageHeading :title="builtInView.label" />
  <TaskList v-if="tasks" :tasks="tasks" :empty-icon="builtInView.icon" empty-text="Tasks you add will show up here." />
  <EmptyState v-else :icon="builtInView.icon" title="No tasks" text="Tasks you add will show up here." />
</template>
