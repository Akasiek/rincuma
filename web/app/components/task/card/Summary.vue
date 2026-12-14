<script setup lang="ts">
import type { Task } from "#shared/types/task";
import TaskCardDueDate from "./DueDate.vue";
import { recurrenceSummary } from "~/utils/taskRecurrencePattern";

const { task } = defineProps<{ task: Task; descriptionId: string }>();
const route = useRoute();
const descriptionOpen = defineModel<boolean>("descriptionOpen", { default: false });
const checklist = computed(() => checklistProgress(task.description));
</script>

<template>
  <div class="min-w-0 flex-1">
    <h3
      class="font-serif text-[0.9em] leading-6 font-normal wrap-anywhere"
      :class="{
        'text-light-subtle line-through decoration-light-muted/50 dark:text-dark-subtle dark:decoration-dark-muted/50':
          task.completed_at,
      }"
    >
      <NuxtLink
        :to="{
          path: route.path,
          query: { ...route.query, task: String(task.id) },
          hash: route.hash,
        }"
        class="rounded-sm hover:underline focus-visible:outline-2 focus-visible:outline-offset-2"
        :aria-label="`Edit task: ${task.name}`"
        data-task-edit-link
      >
        {{ task.name }}
      </NuxtLink>
    </h3>
    <div
      v-if="
        task.due_at || task.due_on || task.description || task.recurrence || task.parent_id !== null
      "
      class="mt-0.5 flex flex-wrap items-center gap-x-2.5 gap-y-1 text-[0.7em] leading-4 text-light-subtle dark:text-dark-subtle"
    >
      <TaskCardDueDate
        v-if="task.due_at || task.due_on"
        :due-at="task.due_at"
        :due-on="task.due_on"
        :completed="!!task.completed_at"
      />

      <span v-if="task.recurrence" class="inline-flex items-center gap-1 font-sans">
        <Icon name="carbon:renew" class="size-3" aria-hidden="true" />
        {{ recurrenceSummary(task.recurrence) }}
      </span>

      <span v-if="task.parent_id !== null" class="inline-flex items-center gap-1 font-sans">
        <Icon name="carbon:tree-view-alt" class="size-3" aria-hidden="true" />
        Subtask
      </span>

      <button
        v-if="task.description"
        type="button"
        class="inline-flex cursor-pointer items-center gap-1 rounded-sm font-sans hover:text-light-text dark:hover:text-dark-text"
        :aria-expanded="descriptionOpen"
        :aria-controls="descriptionId"
        @click="descriptionOpen = !descriptionOpen"
      >
        <Icon name="carbon:text-align-left" class="size-3" aria-hidden="true" />
        {{ descriptionOpen ? "Hide details" : "Details" }}
        <template v-if="checklist">
          <span class="tabular-nums" aria-hidden="true">
            {{ checklist.done }}/{{ checklist.total }}
          </span>
          <span class="sr-only">
            , {{ checklist.done }} of {{ checklist.total }} checklist items done
          </span>
        </template>
      </button>
    </div>
  </div>
</template>
