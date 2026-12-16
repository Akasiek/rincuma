<script setup lang="ts">
import {
  AlertDialogAction,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogOverlay,
  AlertDialogPortal,
  AlertDialogRoot,
  AlertDialogTitle,
} from 'reka-ui';
import AppButton from '@/components/ui/AppButton.vue';

const { description = 'Your profile has changes that are not saved yet.', leaveLabel = 'Discard and leave' } =
  defineProps<{
    open: boolean;
    description?: string;
    leaveLabel?: string;
  }>();
defineEmits<{ stay: []; leave: [] }>();
</script>

<template>
  <AlertDialogRoot :open="open">
    <AlertDialogPortal>
      <AlertDialogOverlay class="fixed inset-0 z-50 bg-black/40" />
      <AlertDialogContent
        class="fixed top-1/2 left-1/2 z-50 grid w-[min(24rem,calc(100%-2rem))] -translate-x-1/2 -translate-y-1/2 gap-4 rounded-lg border border-light-highlight-med bg-light-surface p-6 text-light-text shadow-lg dark:border-dark-highlight-med dark:bg-dark-surface dark:text-dark-text"
        @escape-key-down="$emit('stay')"
      >
        <AlertDialogTitle class="text-lg font-bold">Discard unsaved changes?</AlertDialogTitle>
        <AlertDialogDescription class="text-sm">{{ description }}</AlertDialogDescription>
        <div class="flex justify-end gap-2">
          <AlertDialogCancel as-child>
            <AppButton size="sm" @click="$emit('stay')">Stay</AppButton>
          </AlertDialogCancel>
          <AlertDialogAction as-child>
            <AppButton variant="danger" size="sm" @click="$emit('leave')">
              {{ leaveLabel }}
            </AppButton>
          </AlertDialogAction>
        </div>
      </AlertDialogContent>
    </AlertDialogPortal>
  </AlertDialogRoot>
</template>
