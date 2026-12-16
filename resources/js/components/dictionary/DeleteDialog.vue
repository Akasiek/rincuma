<script setup lang="ts">
import { router } from '@inertiajs/vue3';
import {
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogOverlay,
  AlertDialogPortal,
  AlertDialogRoot,
  AlertDialogTitle,
} from 'reka-ui';
import { ref } from 'vue';
import AppButton from '@/components/ui/AppButton.vue';
import type { DictionaryKind, Project, Tag } from '@/types/dictionary';

/** Asks before deleting `record`, which is null while the dialog is closed. */
const props = defineProps<{ kind: DictionaryKind; record: Project | Tag | null }>();
const emit = defineEmits<{ close: [] }>();
const removing = ref(false);

function close() {
  if (!removing.value) {
    emit('close');
  }
}

function remove() {
  const record = props.record;

  if (!record) {
    return;
  }

  removing.value = true;
  router.delete(`/${props.kind}s/${record.id}`, {
    preserveScroll: true,
    preserveState: true,
    onFinish: () => {
      removing.value = false;
      emit('close');
    },
  });
}
</script>

<template>
  <AlertDialogRoot :open="!!record" @update:open="close">
    <AlertDialogPortal>
      <AlertDialogOverlay class="fixed inset-0 z-50 bg-black/40" />
      <AlertDialogContent
        :aria-busy="removing"
        class="fixed top-1/2 left-1/2 z-50 grid w-[min(24rem,calc(100%-2rem))] -translate-x-1/2 -translate-y-1/2 gap-4 rounded-lg border border-light-highlight-med bg-light-surface p-6 text-light-text shadow-lg dark:border-dark-highlight-med dark:bg-dark-surface dark:text-dark-text"
      >
        <AlertDialogTitle class="text-lg font-bold">Delete {{ kind }}?</AlertDialogTitle>
        <AlertDialogDescription class="font-sans text-sm break-words">
          Delete “{{ record?.name }}”? Tasks will be kept; their {{ kind }} assignment will be removed. This cannot be
          undone.
        </AlertDialogDescription>
        <div class="flex justify-end gap-2">
          <AlertDialogCancel as-child>
            <AppButton size="sm" :disabled="removing">Cancel</AppButton>
          </AlertDialogCancel>
          <AppButton variant="danger" size="sm" :loading="removing" @click="remove">Delete {{ kind }}</AppButton>
        </div>
      </AlertDialogContent>
    </AlertDialogPortal>
  </AlertDialogRoot>
</template>
