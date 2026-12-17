<script setup lang="ts">
import type { Component } from 'vue';
import TaskCard from '@/components/task/TaskCard.vue';
import EmptyState from '@/components/ui/EmptyState.vue';
import type { Task } from '@/types/task';

defineProps<{ tasks: Task[]; emptyIcon: Component; emptyText: string }>();
</script>

<template>
  <ul v-if="tasks.length" class="mt-4 flex flex-col pb-24" aria-label="Tasks">
    <li v-for="task in tasks" :key="task.id">
      <TaskCard :task="task" />
    </li>
  </ul>
  <EmptyState v-else :icon="emptyIcon" title="No tasks" :text="emptyText" />
</template>
