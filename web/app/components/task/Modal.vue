<script setup lang="ts">
import ErrorCard from "./ErrorCard.vue";

const open = defineModel<boolean>("open", { default: false });
const {
  formId,
  errors = [],
  isSubmitting = false,
  title,
  saveDisabled = false,
} = defineProps<{
  title: string;
  formId: string;
  saveDisabled?: boolean;
  errorSummaryId: string;
  errors?: { fieldId?: string; message: string }[];
  isSubmitting?: boolean;
}>();

function focusField(fieldId: string) {
  document.getElementById(fieldId)?.focus();
}

function focusName(event: Event) {
  const nameField = document.getElementById(`${formId}-name`);
  if (nameField) {
    event.preventDefault();
    nameField.focus();
  }
}
</script>

<template>
  <BaseModal
    v-model:open="open"
    :title="title"
    @open-auto-focus="focusName"
    class="task-form-modal isolate flex max-h-[calc(100dvh-6rem)] w-[calc(100%-2rem)] max-w-lg flex-col overflow-visible font-serif text-light-text dark:text-dark-text"
  >
    <template v-if="$slots.trigger" #trigger>
      <slot name="trigger" />
    </template>
    <div aria-hidden="true" class="pointer-events-none absolute inset-0 z-0">
      <div
        class="h-full w-full -translate-x-1 rotate-5 rounded-md bg-light-base dark:bg-dark-base"
      />
    </div>
    <DecorationsPaperclipBack
      aria-hidden="true"
      class="pointer-events-none absolute -top-8 left-1/3 -z-10 h-auto w-8 rotate-24 drop-shadow-[1px_2px_1px_#00000033]"
    />
    <div
      class="relative z-10 min-h-0 overflow-y-auto rounded-md border-2 border-transparent bg-light-base shadow-[0_0_1em_#00000088] dark:bg-dark-base"
    >
      <slot />
    </div>

    <ErrorCard :summary-id="errorSummaryId" :errors="errors" @focus-field="focusField" />

    <DecorationsPaperclipFront
      aria-hidden="true"
      class="pointer-events-none absolute -top-8 left-1/3 z-15 h-auto w-8 rotate-24 drop-shadow-[1px_2px_1px_#00000033]"
    />

    <button
      type="button"
      :aria-label="`Close ${title.toLowerCase()}`"
      class="absolute -top-4 -right-4 z-20 flex size-10 -rotate-2 cursor-pointer items-center justify-center rounded-md border-2 border-transparent bg-light-love shadow-[0_0_1em_#00000044] brightness-90 transition duration-160 ease-(--ease-out-strong) hover:scale-105 hover:rotate-0 hover:brightness-100 focus-visible:scale-105 focus-visible:rotate-0 focus-visible:brightness-100 enabled:active:scale-97 motion-reduce:active:scale-100 dark:bg-dark-love"
      @click="() => (open = false)"
    >
      <Icon name="carbon:close" class="size-8 text-light-base dark:text-dark-base" />
    </button>

    <div v-if="$slots.actions" class="absolute -bottom-4 -left-4 z-20">
      <slot name="actions" />
    </div>

    <button
      type="submit"
      :form="formId"
      :disabled="isSubmitting || saveDisabled"
      :aria-busy="isSubmitting"
      aria-label="Save task"
      class="absolute -right-6 -bottom-4 z-20 flex size-12 rotate-1 cursor-pointer items-center justify-center rounded-md border-2 border-transparent bg-light-base shadow-[0_0_1em_#00000044] brightness-90 transition duration-160 ease-(--ease-out-strong) hover:scale-105 hover:rotate-0 hover:brightness-100 focus-visible:scale-105 focus-visible:rotate-0 focus-visible:brightness-100 enabled:active:scale-97 disabled:cursor-wait disabled:opacity-60 motion-reduce:active:scale-100 dark:bg-dark-pine"
    >
      <Icon name="carbon:save" class="size-8 text-light-text dark:text-dark-text" />
    </button>
  </BaseModal>
</template>

<style>
.task-form-modal[data-state="open"] {
  animation: task-form-in 180ms var(--ease-out-strong);
}
.task-form-modal[data-state="closed"] {
  animation: task-form-out 120ms var(--ease-out-strong) forwards;
}
@keyframes task-form-in {
  from {
    opacity: 0;
    transform: translateY(6px) scale(0.98);
  }
  to {
    opacity: 1;
    transform: translateY(0) scale(1);
  }
}
@keyframes task-form-out {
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
  .task-form-modal[data-state="open"] {
    animation-name: motion-fade-in;
  }

  .task-form-modal[data-state="closed"] {
    animation-name: motion-fade-out;
  }
}
</style>
