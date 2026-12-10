<script setup lang="ts">
import type { Task } from "#shared/types/task";
import type { TaskGroup } from "~/utils/taskList";

defineProps<{ group: TaskGroup }>();

const collapsed = defineModel<boolean>("collapsed", { default: false });
const emit = defineEmits<{ updated: [task: Task] }>();
</script>

<template>
  <section :aria-label="group.label">
    <h2>
      <button
        type="button"
        class="mb-1 flex w-full cursor-pointer items-center gap-2 rounded-md py-2 text-left font-serif text-sm font-semibold"
        :class="{
          'text-light-love dark:text-dark-love': group.id === 'overdue',
          'text-light-subtle dark:text-dark-subtle': group.id === 'completed',
        }"
        :aria-expanded="!collapsed"
        :aria-controls="`${group.id}-tasks`"
        @click="collapsed = !collapsed"
      >
        <Icon
          name="carbon:chevron-down"
          :class="{ '-rotate-90': collapsed }"
          class="size-3.5 shrink-0 transition-transform duration-150 ease-(--ease-out-strong) motion-reduce:transition-none"
          aria-hidden="true"
        />
        <span>{{ group.label }}</span>
        <span
          class="font-mono text-xs font-normal text-light-subtle tabular-nums dark:text-dark-subtle"
        >
          {{ group.tasks.length }}
        </span>
      </button>
    </h2>
    <!-- Collapsing shrinks the row to 0fr instead of display: none, so tasks keep real positions for TransitionGroup. -->
    <div :id="`${group.id}-tasks`" class="task-section" :data-collapsed="collapsed">
      <div class="min-h-0 overflow-clip [overflow-clip-margin:0.5rem]">
        <TransitionGroup tag="ul" name="task-list" class="relative">
          <li v-for="task in group.tasks" :key="task.id" class="min-w-0">
            <TaskCard :task="task" @updated="emit('updated', $event)" />
          </li>
        </TransitionGroup>
      </div>
    </div>
  </section>
</template>

<style scoped>
/* Opening grows the group to its measured height; closing hides it from focus and screen readers once the row has collapsed. */
.task-section {
  display: grid;
  grid-template-rows: 1fr;
  transition:
    grid-template-rows 200ms var(--ease-out-strong),
    opacity 200ms var(--ease-out-strong);
}

.task-section[data-collapsed="true"] {
  grid-template-rows: 0fr;
  opacity: 0;
  visibility: hidden;
  transition:
    grid-template-rows 150ms var(--ease-out-strong),
    opacity 150ms var(--ease-out-strong),
    visibility 0s 150ms;
}

/* A task leaving the list fades up in place while the tasks below slide into its slot. */
.task-list-move {
  transition: transform 200ms var(--ease-out-strong);
}

.task-list-leave-active {
  position: absolute;
  inset-inline: 0;
  transition:
    opacity 150ms var(--ease-out-strong),
    transform 150ms var(--ease-out-strong);
}

.task-list-leave-to {
  opacity: 0;
  transform: translateY(-4px);
}

@media (prefers-reduced-motion: reduce) {
  .task-section {
    transition: opacity 200ms var(--ease-out-strong);
  }

  .task-section[data-collapsed="true"] {
    transition:
      opacity 150ms var(--ease-out-strong),
      visibility 0s 150ms;
  }

  .task-list-move {
    transition: none;
  }

  .task-list-leave-to {
    transform: none;
  }
}
</style>
