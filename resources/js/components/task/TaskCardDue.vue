<script setup lang="ts">
import { computed } from 'vue';
import { useMinuteClock } from '@/composables/useMinuteClock';
import { formatDue, isOverdue } from '@/lib/dates';
import type { Task } from '@/types/task';
import IconCalendar from '~icons/carbon/calendar';

const { task } = defineProps<{ task: Task }>();
const now = useMinuteClock();
const label = computed(() => formatDue(task, now.value));
const overdue = computed(() => isOverdue(task, now.value));
</script>

<template>
  <time
    v-if="label"
    :datetime="task.due_at ?? task.due_on ?? undefined"
    :title="overdue ? `Overdue: ${label}` : `Due ${label}`"
    class="inline-flex items-center gap-1 font-sans"
    :class="
      overdue
        ? 'text-light-love dark:text-dark-love'
        : task.completed_at
          ? 'text-light-subtle dark:text-dark-subtle'
          : 'text-light-pine dark:text-dark-foam'
    "
  >
    <IconCalendar class="size-3" aria-hidden="true" />
    {{ label }}
    <span v-if="overdue" class="sr-only">, overdue</span>
  </time>
</template>
