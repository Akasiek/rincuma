<script setup lang="ts">
import { DialogContent, DialogOverlay, DialogPortal, DialogRoot, DialogTitle } from 'reka-ui';
import { onMounted, ref } from 'vue';
import PaperclipBack from '@/components/decorations/PaperclipBack.vue';
import PaperclipFront from '@/components/decorations/PaperclipFront.vue';
import TaskErrorCard, { type TaskError } from '@/components/task/TaskErrorCard.vue';
import ShortcutKey from '@/components/ui/ShortcutKey.vue';
import IconCircleDash from '~icons/carbon/circle-dash';
import IconClose from '~icons/carbon/close';
import IconSave from '~icons/carbon/save';

/** The paper card around the task form, with close and save on its corners and the errors below it. */
const props = defineProps<{
  open: boolean;
  title: string;
  /** The form the corner save button submits; its name field is `${formId}-name`. */
  formId: string;
  errorSummaryId: string;
  errors: TaskError[];
  saving: boolean;
}>();
/** The parent decides whether a close request closes the modal, e.g. after asking about unsaved changes. */
const emit = defineEmits<{ close: [] }>();
const modKey = ref('Ctrl');

onMounted(() => {
  if (/Mac|iPhone|iPad/.test(navigator.userAgent)) {
    modKey.value = '⌘';
  }
});

function requestClose(open: boolean) {
  if (!open) {
    emit('close');
  }
}

/** Tiptap marks Escape as handled, which stops reka from closing the modal; treat it as a close request anyway. */
function closeOnHandledEscape(event: KeyboardEvent) {
  if (event.defaultPrevented) {
    emit('close');
  }
}

/** Waits a moment: Tiptap puts the new task's name field on the page only after the modal has opened. */
function focusName(event: Event) {
  event.preventDefault();
  setTimeout(() => document.getElementById(`${props.formId}-name`)?.focus());
}
</script>

<template>
  <DialogRoot :open="open" @update:open="requestClose">
    <DialogPortal>
      <DialogOverlay class="modal-overlay fixed inset-0 z-50 bg-black/40" />
      <DialogContent
        :aria-describedby="undefined"
        class="task-modal fixed top-1/2 left-1/2 isolate z-50 flex max-h-[calc(100dvh-6rem)] w-[calc(100%-2rem)] max-w-xl -translate-x-1/2 -translate-y-1/2 flex-col overflow-visible font-serif text-light-text dark:text-dark-text"
        @open-auto-focus="focusName"
        @escape-key-down="closeOnHandledEscape"
      >
        <DialogTitle as="span" class="sr-only">{{ title }}</DialogTitle>

        <div aria-hidden="true" class="pointer-events-none absolute inset-0 z-0">
          <div class="h-full w-full -translate-x-1 rotate-5 rounded-md bg-light-base dark:bg-dark-base" />
        </div>
        <PaperclipBack
          aria-hidden="true"
          class="pointer-events-none absolute -top-8 left-1/3 -z-10 h-auto w-8 rotate-24 drop-shadow-[1px_2px_1px_#00000033]"
        />
        <div
          class="relative z-10 min-h-0 overflow-y-auto rounded-md border-2 border-transparent bg-light-base shadow-[0_0_1em_#00000088] dark:bg-dark-base"
        >
          <slot />
        </div>

        <TaskErrorCard :summary-id="errorSummaryId" :errors="errors" />

        <PaperclipFront
          aria-hidden="true"
          class="pointer-events-none absolute -top-8 left-1/3 z-15 h-auto w-8 rotate-24 drop-shadow-[1px_2px_1px_#00000033]"
        />

        <button
          type="button"
          :aria-label="`Close ${title.toLowerCase()}`"
          class="absolute -top-4 -right-4 z-20 flex size-10 -rotate-2 cursor-pointer items-center justify-center rounded-md border-2 border-transparent bg-light-overlay shadow-[0_0_1em_#00000044] brightness-90 transition duration-160 ease-(--ease-out-strong) hover:scale-105 hover:rotate-0 hover:brightness-100 focus-visible:scale-105 focus-visible:rotate-0 focus-visible:brightness-100 enabled:active:scale-97 motion-reduce:active:scale-100 dark:bg-dark-overlay"
          @click="emit('close')"
        >
          <IconClose class="size-8 text-light-text dark:text-dark-text" aria-hidden="true" />
        </button>

        <div v-if="$slots.actions" class="absolute -bottom-4 -left-4 z-20">
          <slot name="actions" />
        </div>

        <div class="group absolute -right-6 -bottom-4 z-20">
          <span
            class="pointer-events-none absolute right-0 bottom-full mb-2 rounded-md bg-light-base p-1 whitespace-nowrap text-light-subtle opacity-0 shadow-[0_0_1em_#00000044] transition-opacity duration-150 ease-(--ease-out-strong) group-hover:opacity-100 group-has-[:focus-visible]:opacity-100 dark:bg-dark-base dark:text-dark-subtle pointer-coarse:hidden"
          >
            <ShortcutKey :shortcut="`${modKey} ↵`" />
          </span>

          <button
            type="submit"
            :form="formId"
            :disabled="saving"
            :aria-busy="saving"
            aria-label="Save task"
            aria-keyshortcuts="Control+Enter Meta+Enter"
            class="flex size-12 rotate-1 cursor-pointer items-center justify-center rounded-md border-2 border-transparent bg-light-base shadow-[0_0_1em_#00000044] brightness-90 transition duration-160 ease-(--ease-out-strong) hover:scale-105 hover:rotate-0 hover:brightness-100 focus-visible:scale-105 focus-visible:rotate-0 focus-visible:brightness-100 enabled:active:scale-97 disabled:cursor-wait disabled:opacity-60 motion-reduce:active:scale-100 dark:bg-dark-pine"
          >
            <IconCircleDash
              v-if="saving"
              class="size-8 animate-spin text-light-text motion-reduce:animate-none dark:text-dark-text"
              aria-hidden="true"
            />
            <IconSave v-else class="size-8 text-light-text dark:text-dark-text" aria-hidden="true" />
          </button>
        </div>
      </DialogContent>
    </DialogPortal>
  </DialogRoot>
</template>

<style scoped>
.modal-overlay[data-state='open'] {
  animation: motion-fade-in 180ms var(--ease-out-strong);
}

.modal-overlay[data-state='closed'] {
  animation: motion-fade-out 120ms var(--ease-out-strong) forwards;
}

.task-modal[data-state='open'] {
  animation: task-modal-in 180ms var(--ease-out-strong);
}

.task-modal[data-state='closed'] {
  animation: task-modal-out 120ms var(--ease-out-strong) forwards;
}

@keyframes task-modal-in {
  from {
    opacity: 0;
    transform: translateY(6px) scale(0.98);
  }
  to {
    opacity: 1;
    transform: translateY(0) scale(1);
  }
}

@keyframes task-modal-out {
  from {
    opacity: 1;
    transform: translateY(0) scale(1);
  }
  to {
    opacity: 0;
    transform: translateY(6px) scale(0.98);
  }
}

@media (prefers-reduced-motion: reduce) {
  .task-modal[data-state='open'] {
    animation-name: motion-fade-in;
  }

  .task-modal[data-state='closed'] {
    animation-name: motion-fade-out;
  }
}
</style>
