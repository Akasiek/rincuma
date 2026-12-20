<script setup lang="ts">
import { ref } from 'vue';
import TaskSection from '@/components/task/TaskSection.vue';
import type { TaskGroup } from '@/types/task';
import IconTask from '~icons/carbon/task';

defineProps<{ groups: TaskGroup[] }>();
/** Completed starts collapsed. Visiting another page mounts a new list, which resets this. */
const collapsed = ref<Record<string, boolean>>({ completed: true });
</script>

<template>
  <div v-if="groups.length" class="space-y-8">
    <TaskSection v-for="group in groups" :key="group.key" v-model:collapsed="collapsed[group.key]" :group="group" />
  </div>
  <div v-else class="py-12 text-center">
    <IconTask class="mx-auto size-8 text-light-subtle dark:text-dark-subtle" aria-hidden="true" />
    <h2 class="mt-3 text-base font-medium">No tasks in this view</h2>
    <p class="mt-1.5 font-sans text-xs text-light-subtle dark:text-dark-subtle">
      Add a task above, or press C. Tasks appear here when they match this view.
    </p>
  </div>
</template>
