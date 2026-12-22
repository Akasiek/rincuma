<script setup lang="ts">
import { computed } from 'vue';
import PageHeading from '@/components/layout/PageHeading.vue';
import type { TaskGroup } from '@/types/task';
import IconCheckmark from '~icons/carbon/checkmark';
import IconCircleDash from '~icons/carbon/circle-dash';

const props = defineProps<{ title: string; groups: TaskGroup[] }>();
const tasks = computed(() => props.groups.flatMap((group) => group.tasks));
const completedCount = computed(() => tasks.value.filter((task) => task.completed_at).length);
const activeCount = computed(() => tasks.value.length - completedCount.value);
</script>

<template>
  <PageHeading :title="title">
    <template #before><slot name="before" /></template>
    <span
      class="mb-0.5 rounded-md bg-light-highlight-med/5 px-2 py-0.5 font-mono text-xs text-light-subtle tabular-nums dark:bg-dark-highlight-med/50 dark:text-dark-subtle"
    >
      {{ tasks.length }}
    </span>
    <slot />
    <template #below>
      <p
        class="mt-2 flex flex-wrap items-center gap-x-4 gap-y-1 font-sans text-xs text-light-subtle dark:text-dark-subtle"
      >
        <span class="inline-flex items-center gap-1.5">
          <IconCircleDash class="size-3.5" aria-hidden="true" />
          {{ activeCount }} active
        </span>
        <span class="inline-flex items-center gap-1.5">
          <IconCheckmark class="size-3.5" aria-hidden="true" />
          {{ completedCount }} completed
        </span>
      </p>
    </template>
  </PageHeading>
</template>
