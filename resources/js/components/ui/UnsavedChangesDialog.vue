<script setup lang="ts">
import { AlertDialogDescription } from 'reka-ui';
import AppButton from '@/components/ui/AppButton.vue';
import ConfirmDialog from '@/components/ui/ConfirmDialog.vue';

/** While `saving`, leaving waits: the visit continues on its own once the save is done. */
defineProps<{ open: boolean; saving?: boolean }>();
defineEmits<{ stay: []; leave: [] }>();
</script>

<template>
  <ConfirmDialog :open="open" title="Unsaved changes" :busy="saving" @close="$emit('stay')">
    <AlertDialogDescription class="mt-3 font-sans text-sm leading-relaxed text-light-subtle dark:text-dark-subtle">
      {{
        saving
          ? 'Your changes are being saved. Please wait before leaving.'
          : 'You have unsaved changes. Discard them and leave?'
      }}
    </AlertDialogDescription>
    <div class="mt-6 flex flex-wrap gap-3">
      <AppButton @click="$emit('stay')">Stay</AppButton>
      <AppButton variant="danger" :disabled="saving" @click="$emit('leave')">Discard and leave</AppButton>
    </div>
  </ConfirmDialog>
</template>
