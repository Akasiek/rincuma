<script setup lang="ts">
import TaskCard from '@/components/task/TaskCard.vue';
import type { TaskGroup } from '@/types/task';
import IconChevronDown from '~icons/carbon/chevron-down';

defineProps<{ group: TaskGroup }>();
const collapsed = defineModel<boolean>('collapsed', { required: true });
</script>

<template>
  <section :aria-label="group.label">
    <h2>
      <button
        type="button"
        class="mb-1 flex w-full cursor-pointer items-center gap-2 rounded-md py-2 text-left font-serif text-sm font-semibold"
        :class="{
          'text-light-love dark:text-dark-love': group.key === 'overdue',
          'text-light-subtle dark:text-dark-subtle': group.key === 'completed',
        }"
        :aria-expanded="!collapsed"
        :aria-controls="`group-${group.key}`"
        @click="collapsed = !collapsed"
      >
        <IconChevronDown
          :class="{ '-rotate-90': collapsed }"
          class="size-3.5 shrink-0 transition-transform duration-150 ease-(--ease-out-strong) motion-reduce:transition-none"
          aria-hidden="true"
        />
        <span>{{ group.label }}</span>
        <span class="font-mono text-xs font-normal text-light-subtle tabular-nums dark:text-dark-subtle">
          {{ group.tasks.length }}
        </span>
      </button>
    </h2>
    <!-- Collapsing shrinks the row to 0fr instead of display: none, so it can animate. -->
    <div :id="`group-${group.key}`" class="task-section" :data-collapsed="collapsed">
      <ul class="min-h-0 overflow-clip [overflow-clip-margin:0.5rem]">
        <li v-for="task in group.tasks" :key="task.id" class="min-w-0">
          <TaskCard :task="task" />
        </li>
      </ul>
    </div>
  </section>
</template>

<style scoped>
/* Closing hides the tasks from focus and screen readers once the row has collapsed. */
.task-section {
  display: grid;
  grid-template-rows: 1fr;
  transition:
    grid-template-rows 200ms var(--ease-out-strong),
    opacity 200ms var(--ease-out-strong);
}

.task-section[data-collapsed='true'] {
  grid-template-rows: 0fr;
  opacity: 0;
  visibility: hidden;
  transition:
    grid-template-rows 150ms var(--ease-out-strong),
    opacity 150ms var(--ease-out-strong),
    visibility 0s 150ms;
}

@media (prefers-reduced-motion: reduce) {
  .task-section {
    transition: opacity 200ms var(--ease-out-strong);
  }

  .task-section[data-collapsed='true'] {
    transition:
      opacity 150ms var(--ease-out-strong),
      visibility 0s 150ms;
  }
}
</style>
