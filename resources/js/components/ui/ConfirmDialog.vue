<script setup lang="ts">
import { AlertDialogContent, AlertDialogOverlay, AlertDialogPortal, AlertDialogRoot, AlertDialogTitle } from 'reka-ui';

/** The legacy confirmation card. The slot holds the description and the buttons. */
defineProps<{ open: boolean; title: string; busy?: boolean }>();
/** Escape asks to close too; the parent decides, e.g. not while deleting. */
const emit = defineEmits<{ close: [] }>();

function requestClose(open: boolean) {
  if (!open) {
    emit('close');
  }
}
</script>

<template>
  <AlertDialogRoot :open="open" @update:open="requestClose">
    <AlertDialogPortal>
      <AlertDialogOverlay class="confirm-overlay fixed inset-0 z-60 bg-black/40" />
      <AlertDialogContent
        :aria-busy="busy"
        class="confirm-content fixed top-1/2 left-1/2 z-60 max-h-[calc(100dvh-2rem)] w-[calc(100%-2rem)] max-w-sm -translate-x-1/2 -translate-y-1/2 overflow-y-auto rounded-md bg-light-surface p-6 font-serif text-light-text dark:bg-dark-surface dark:text-dark-text"
      >
        <AlertDialogTitle class="text-xl font-bold">{{ title }}</AlertDialogTitle>
        <slot />
      </AlertDialogContent>
    </AlertDialogPortal>
  </AlertDialogRoot>
</template>

<style scoped>
.confirm-overlay[data-state='open'] {
  animation: motion-fade-in 180ms var(--ease-out-strong);
}

.confirm-overlay[data-state='closed'] {
  animation: motion-fade-out 120ms var(--ease-out-strong) forwards;
}

.confirm-content[data-state='open'] {
  animation: confirm-in 180ms var(--ease-out-strong);
}

.confirm-content[data-state='closed'] {
  animation: confirm-out 120ms var(--ease-out-strong) forwards;
}

@keyframes confirm-in {
  from {
    opacity: 0;
    transform: translateY(8px) scale(0.97);
  }
  to {
    opacity: 1;
    transform: translateY(0) scale(1);
  }
}

@keyframes confirm-out {
  from {
    opacity: 1;
    transform: translateY(0) scale(1);
  }
  to {
    opacity: 0;
    transform: translateY(8px) scale(0.97);
  }
}

@media (prefers-reduced-motion: reduce) {
  .confirm-content[data-state='open'] {
    animation-name: motion-fade-in;
  }

  .confirm-content[data-state='closed'] {
    animation-name: motion-fade-out;
  }
}
</style>
