<script setup lang="ts">
import { Link, router, usePage } from '@inertiajs/vue3';
import { useToastManager } from 'reka-ui';
import { computed, ref, useId } from 'vue';
import TaskCardDue from '@/components/task/TaskCardDue.vue';
import TaskCardRepeat from '@/components/task/TaskCardRepeat.vue';
import TaskCompletionButton from '@/components/task/TaskCompletionButton.vue';
import TaskDescription from '@/components/task/TaskDescription.vue';
import TaskMetadata from '@/components/task/TaskMetadata.vue';
import { checklistProgress } from '@/lib/description';
import { activeRecurrenceRule } from '@/lib/recurrence';
import type { Task } from '@/types/task';
import IconTextAlignLeft from '~icons/carbon/text-align-left';

const { task } = defineProps<{ task: Task }>();
const page = usePage();
const toast = useToastManager();
const completing = ref(false);
const descriptionOpen = ref(false);
const descriptionId = useId();
const checklist = computed(() => checklistProgress(task.description));
const isDue = computed(() => !!task.due_at || !!task.due_on);
const recurrenceRule = computed(() => activeRecurrenceRule(task));
const hasSummary = computed(() => isDue.value || !!recurrenceRule.value || !!task.description);
const editorHref = computed(() => `${page.url.split('?')[0]}?task=${task.id}`);

/** Completed tasks show in lists too, so the button also reopens. */
function toggleCompletion() {
  completing.value = true;
  router.visit(`/tasks/${task.id}/complete`, {
    method: task.completed_at ? 'delete' : 'post',
    preserveScroll: true,
    preserveState: true,
    // A series can refuse, e.g. reopening an occurrence whose next one was already changed.
    onError: (errors) => {
      const title = task.completed_at ? 'Could not reopen task' : 'Could not complete task';
      toast.add({ title, description: errors.completed_at ?? 'Please try again.', status: 'error' });
    },
    onFinish: () => {
      completing.value = false;
    },
  });
}

/** Clicking empty card space opens the editor; controls, links, the open description and text selection keep their own behavior. */
function openEditor(event: MouseEvent) {
  const target = event.target as HTMLElement;
  const clickedControl = !!target.closest('a, button, input, label, select, textarea, [data-task-description]');
  const selectingText = !!window.getSelection()?.toString();
  if (clickedControl || selectingText) {
    return;
  }

  const card = event.currentTarget as HTMLElement;
  card.querySelector<HTMLAnchorElement>('[data-task-edit-link]')?.click();
}
</script>

<template>
  <article
    class="group relative cursor-pointer rounded-md px-2 py-2.5 transition-colors focus-within:bg-light-highlight-low/70 hover:bg-light-highlight-low/70 dark:focus-within:bg-dark-highlight-low dark:hover:bg-dark-highlight-low"
    @click="openEditor"
  >
    <div
      class="pointer-events-none absolute right-2 bottom-0 left-10 border-b border-light-highlight-med/60 dark:border-dark-highlight-med/60"
    />
    <div class="flex items-start gap-2">
      <TaskCompletionButton
        class="-mt-0.5 shrink-0"
        :completed="!!task.completed_at"
        :saving="completing"
        :priority="task.priority"
        @toggle="toggleCompletion"
      />
      <div class="min-w-0 flex-1">
        <div class="flex flex-col gap-x-5 gap-y-1.5 sm:flex-row sm:items-start">
          <div class="min-w-0 flex-1">
            <h3
              class="font-serif text-[0.9em] leading-6 font-normal wrap-anywhere"
              :class="{
                'text-light-subtle line-through decoration-light-muted/50 dark:text-dark-subtle dark:decoration-dark-muted/50':
                  task.completed_at,
              }"
            >
              <Link
                :href="editorHref"
                :only="['task']"
                preserve-state
                preserve-scroll
                :aria-label="`Edit task: ${task.name}`"
                class="rounded-sm hover:underline focus-visible:outline-2 focus-visible:outline-offset-2"
                data-task-edit-link
              >
                {{ task.name }}
              </Link>
            </h3>
            <div
              v-if="hasSummary"
              class="mt-0.5 flex flex-wrap items-center gap-x-2.5 gap-y-1 text-[0.7em] leading-4 text-light-subtle dark:text-dark-subtle"
            >
              <TaskCardDue v-if="isDue" :task="task" />
              <TaskCardRepeat v-if="recurrenceRule" :rule="recurrenceRule" />
              <button
                v-if="task.description"
                type="button"
                class="inline-flex cursor-pointer items-center gap-1 rounded-sm font-sans hover:text-light-text dark:hover:text-dark-text"
                :aria-expanded="descriptionOpen"
                :aria-controls="descriptionId"
                @click="descriptionOpen = !descriptionOpen"
              >
                <IconTextAlignLeft class="size-3" aria-hidden="true" />
                {{ descriptionOpen ? 'Hide details' : 'Details' }}
                <template v-if="checklist">
                  <span class="tabular-nums" aria-hidden="true">{{ checklist.done }}/{{ checklist.total }}</span>
                  <span class="sr-only">, {{ checklist.done }} of {{ checklist.total }} checklist items done</span>
                </template>
              </button>
            </div>
          </div>
          <TaskMetadata :task="task" />
        </div>
        <TaskDescription v-if="task.description" :id="descriptionId" :task="task" :open="descriptionOpen" />
      </div>
    </div>
  </article>
</template>
