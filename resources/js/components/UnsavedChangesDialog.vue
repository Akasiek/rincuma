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

defineProps<{ open: boolean }>();
defineEmits<{ stay: []; leave: [] }>();
</script>

<template>
  <AlertDialogRoot :open="open">
    <AlertDialogPortal>
      <AlertDialogOverlay class="fixed inset-0 bg-black/30" />
      <AlertDialogContent
        class="fixed top-1/2 left-1/2 grid w-80 -translate-x-1/2 -translate-y-1/2 gap-4 border bg-white p-4"
        @escape-key-down="$emit('stay')"
      >
        <AlertDialogTitle class="font-semibold">Discard unsaved changes?</AlertDialogTitle>
        <AlertDialogDescription class="text-sm"
          >Your profile has changes that are not saved yet.</AlertDialogDescription
        >
        <div class="flex justify-end gap-2">
          <AlertDialogCancel class="border px-3 py-1" @click="$emit('stay')">Stay</AlertDialogCancel>
          <AlertDialogAction class="border px-3 py-1" @click="$emit('leave')">Discard and leave</AlertDialogAction>
        </div>
      </AlertDialogContent>
    </AlertDialogPortal>
  </AlertDialogRoot>
</template>
