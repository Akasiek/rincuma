<script setup lang="ts">
import { DialogContent, DialogOverlay, DialogPortal, DialogRoot, DialogTitle } from 'reka-ui';

const { size = 'lg' } = defineProps<{ open: boolean; title: string; size?: 'sm' | 'lg' }>();
/** The parent decides whether a close request closes the modal, e.g. after asking about unsaved changes. */
const emit = defineEmits<{ close: [] }>();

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
</script>

<template>
  <DialogRoot :open="open" @update:open="requestClose">
    <DialogPortal>
      <DialogOverlay class="modal-overlay fixed inset-0 z-50 bg-black/40" />
      <DialogContent
        :aria-describedby="undefined"
        @escape-key-down="closeOnHandledEscape"
        :class="size === 'sm' ? 'max-w-sm' : 'max-w-lg'"
        class="modal-content fixed top-1/2 left-1/2 z-50 max-h-[calc(100dvh-2rem)] w-[calc(100%-2rem)] -translate-x-1/2 -translate-y-1/2 overflow-y-auto rounded-md bg-light-surface p-6 font-serif text-light-text dark:bg-dark-surface dark:text-dark-text"
      >
        <DialogTitle class="text-xl font-bold">{{ title }}</DialogTitle>
        <slot />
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

.modal-content[data-state='open'] {
  animation: modal-in 180ms var(--ease-out-strong);
}

.modal-content[data-state='closed'] {
  animation: modal-out 120ms var(--ease-out-strong) forwards;
}

@keyframes modal-in {
  from {
    opacity: 0;
    translate: -50% calc(-50% + 8px);
    scale: 0.97;
  }
}

@keyframes modal-out {
  to {
    opacity: 0;
    translate: -50% calc(-50% + 8px);
    scale: 0.97;
  }
}

@media (prefers-reduced-motion: reduce) {
  .modal-content[data-state='open'] {
    animation-name: motion-fade-in;
  }

  .modal-content[data-state='closed'] {
    animation-name: motion-fade-out;
  }
}
</style>
