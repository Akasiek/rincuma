<script setup lang="ts">
import { ref, type Component } from 'vue';
import TaskSection from '@/components/task/TaskSection.vue';
import EmptyState from '@/components/ui/EmptyState.vue';
import type { TaskGroup } from '@/types/task';

defineProps<{ groups: TaskGroup[]; emptyIcon: Component; emptyText: string }>();
/** Completed starts collapsed. Visiting another page mounts a new list, which resets this. */
const collapsed = ref<Record<string, boolean>>({ completed: true });
</script>

<template>
  <div v-if="groups.length" class="mt-4 flex flex-col gap-3 pb-24">
    <TaskSection v-for="group in groups" :key="group.key" v-model:collapsed="collapsed[group.key]" :group="group" />
  </div>
  <EmptyState v-else :icon="emptyIcon" title="No tasks" :text="emptyText" />
</template>
