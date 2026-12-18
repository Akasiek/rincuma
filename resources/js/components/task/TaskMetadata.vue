<script setup lang="ts">
import { computed } from 'vue';
import TaskDueDate from '@/components/task/TaskDueDate.vue';
import { priorities } from '@/lib/priorities';
import type { Task } from '@/types/task';
import IconFlag from '~icons/carbon/flag';
import IconFolder from '~icons/carbon/folder';

const { task } = defineProps<{ task: Task }>();
const priority = computed(() => priorities[task.priority]);
const tint = (color: string | null) => ({
  backgroundColor: `color-mix(in srgb, ${color || 'currentColor'} 8%, transparent)`,
});
</script>

<template>
  <div
    v-if="task.due_at || task.due_on || task.tags.length || task.project || task.priority !== 'none'"
    class="flex max-w-full flex-wrap items-center gap-x-2.5 gap-y-1.5 pt-0.5 text-[11px] leading-5 sm:max-w-[45%] sm:justify-end"
  >
    <TaskDueDate :task="task" />
    <span
      v-for="tag in task.tags"
      :key="tag.id"
      :style="tint(tag.color)"
      :title="`Tag: ${tag.name}`"
      class="inline-flex min-w-0 items-center gap-1 rounded px-1.5 text-light-subtle dark:text-dark-subtle"
    >
      <span
        v-if="tag.color"
        :style="{ backgroundColor: tag.color }"
        class="size-1.5 shrink-0 rounded-full"
        aria-hidden="true"
      />
      <span class="max-w-32 truncate font-sans">{{ tag.name }}</span>
    </span>
    <span
      v-if="task.project"
      :style="tint(task.project.color)"
      :title="`Project: ${task.project.name}`"
      class="inline-flex min-w-0 items-center gap-1 rounded px-1.5 text-light-subtle dark:text-dark-subtle"
    >
      <IconFolder :style="{ color: task.project.color || undefined }" class="size-3 shrink-0" aria-hidden="true" />
      <span class="max-w-36 truncate font-sans">{{ task.project.name }}</span>
    </span>
    <span
      v-if="task.priority !== 'none'"
      :class="priority.color"
      :title="`${priority.label} priority`"
      class="flex items-center"
    >
      <IconFlag class="size-3.5" aria-hidden="true" />
      <span class="sr-only">{{ priority.label }} priority</span>
    </span>
  </div>
</template>
