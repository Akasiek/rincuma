<script setup lang="ts">
import { router } from '@inertiajs/vue3';
import { AlertDialogCancel, AlertDialogDescription } from 'reka-ui';
import { computed, ref } from 'vue';
import AppButton from '@/components/ui/AppButton.vue';
import ConfirmDialog from '@/components/ui/ConfirmDialog.vue';
import { activeRecurrenceRule } from '@/lib/recurrence';
import type { Task } from '@/types/task';

/** Asks before deleting `task`, which is null while the dialog is closed. The toast then offers Undo. */
const props = defineProps<{ task: Task | null; dirty?: boolean }>();
const emit = defineEmits<{ close: [] }>();
const removing = ref(false);
const stopsSeries = computed(() => !!props.task && !!activeRecurrenceRule(props.task));

function close() {
  if (!removing.value) {
    emit('close');
  }
}

function remove() {
  const task = props.task;

  if (!task) {
    return;
  }

  removing.value = true;
  router.delete(`/tasks/${task.id}`, {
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
  <ConfirmDialog :open="!!task" title="Delete task?" :busy="removing" @close="close">
    <AlertDialogDescription
      as="div"
      class="mt-3 space-y-3 font-sans text-sm leading-relaxed break-words text-light-subtle dark:text-dark-subtle"
    >
      <p>Delete “{{ task?.name }}”?</p>
      <p v-if="stopsSeries">This will stop the repeating series. Previous completed occurrences will be kept.</p>
      <p v-if="dirty">Unsaved edits will be discarded.</p>
    </AlertDialogDescription>
    <div class="mt-6 flex justify-end gap-3">
      <AlertDialogCancel as-child>
        <AppButton :disabled="removing">Cancel</AppButton>
      </AlertDialogCancel>
      <AppButton variant="danger" :loading="removing" @click="remove">Delete task</AppButton>
    </div>
  </ConfirmDialog>
</template>
