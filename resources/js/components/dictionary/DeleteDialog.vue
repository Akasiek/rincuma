<script setup lang="ts">
import { router } from '@inertiajs/vue3';
import { AlertDialogCancel, AlertDialogDescription } from 'reka-ui';
import { ref } from 'vue';
import AppButton from '@/components/ui/AppButton.vue';
import ConfirmDialog from '@/components/ui/ConfirmDialog.vue';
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
  <ConfirmDialog :open="!!record" :title="`Delete ${kind}?`" :busy="removing" @close="close">
    <AlertDialogDescription class="mt-3 font-sans text-sm break-words">
      Delete “{{ record?.name }}”? Tasks will be kept; their {{ kind }} assignment will be removed. This cannot be
      undone.
    </AlertDialogDescription>
    <div class="mt-6 flex justify-end gap-3">
      <AlertDialogCancel as-child>
        <AppButton :disabled="removing">Cancel</AppButton>
      </AlertDialogCancel>
      <AppButton variant="danger" :loading="removing" @click="remove">Delete {{ kind }}</AppButton>
    </div>
  </ConfirmDialog>
</template>
