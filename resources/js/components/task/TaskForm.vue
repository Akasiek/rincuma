<script setup lang="ts">
import { useForm } from '@inertiajs/vue3';
import { computed, ref, watch } from 'vue';
import TaskAttributes from '@/components/task/TaskAttributes.vue';
import TaskDeleteDialog from '@/components/task/TaskDeleteDialog.vue';
import AppButton from '@/components/ui/AppButton.vue';
import AppModal from '@/components/ui/AppModal.vue';
import DescriptionEditor from '@/components/ui/DescriptionEditor.vue';
import FormField from '@/components/ui/FormField.vue';
import UnsavedChangesDialog from '@/components/ui/UnsavedChangesDialog.vue';
import { useUnsavedChangesGuard } from '@/composables/useUnsavedChangesGuard';
import { activeRecurrenceRule } from '@/lib/recurrence';
import type { Priority, RecurrenceRule, Task } from '@/types/task';
import IconTrashCan from '~icons/carbon/trash-can';

export type TaskDefaults = { project_id: number | null; tag_ids: number[] };

/** Edits `task`, or creates a task from `defaults` without one. */
const props = defineProps<{ open: boolean; task: Task | null; defaults?: TaskDefaults }>();
const emit = defineEmits<{ close: []; saved: [] }>();
const form = useForm({
  name: '',
  description: null as string | null,
  due_at: null as string | null,
  due_on: null as string | null,
  /** Always sent: `null` turns repeating off, and the server ignores it on an occurrence that isn't active. */
  recurrence: null as RecurrenceRule | null,
  priority: 'none' as Priority,
  project_id: null as number | null,
  tag_ids: [] as number[],
});
const closing = ref(false);
const deleting = ref<Task | null>(null);
const guarded = computed(() => (props.open ? form : null));
const guard = useUnsavedChangesGuard([guarded], '/tasks');
const title = computed(() => (props.task ? 'Edit task' : 'New task'));

watch(
  () => props.open,
  (open) => {
    if (open) {
      fill();
    }
  },
  { immediate: true },
);

function fill() {
  const task = props.task;
  form.defaults({
    name: task?.name ?? '',
    description: task?.description ?? null,
    due_at: task?.due_at ?? null,
    due_on: task?.due_on ?? null,
    recurrence: task ? activeRecurrenceRule(task) : null,
    priority: task?.priority ?? 'none',
    project_id: task ? task.project_id : (props.defaults?.project_id ?? null),
    tag_ids: task ? task.tags.map((tag) => tag.id) : [...(props.defaults?.tag_ids ?? [])],
  });
  form.reset();
  form.clearErrors();
}

function submit() {
  if (form.processing) {
    return;
  }

  const options = {
    preserveScroll: true,
    preserveState: true,
    onSuccess: () => emit('saved'),
    onFinish: () => guard.resume(),
  };

  if (props.task) {
    form.put(`/tasks/${props.task.id}`, options);
  } else {
    form.post('/tasks', options);
  }
}

// Capture phase: Tiptap maps Mod-Enter to a hard break, so stop the event before it reaches the editor.
function submitOnModEnter(event: KeyboardEvent) {
  const isModEnter = event.key === 'Enter' && (event.ctrlKey || event.metaKey);
  if (!isModEnter || event.isComposing) {
    return;
  }

  event.preventDefault();
  event.stopPropagation();
  submit();
}

function requestClose() {
  if (form.processing) {
    return;
  }

  if (form.isDirty) {
    closing.value = true;
    return;
  }

  emit('close');
}

function stay() {
  closing.value = false;
  guard.stay();
}

function leave() {
  const discarding = closing.value;
  closing.value = false;
  emit('close');

  if (!discarding) {
    guard.leave();
  }
}
</script>

<template>
  <AppModal :open="open" :title="title" wide @close="requestClose">
    <form
      class="mt-5"
      novalidate
      :aria-busy="form.processing"
      @submit.prevent="submit"
      @keydown.capture="submitOnModEnter"
    >
      <div class="space-y-5">
        <FormField v-model="form.name" name="name" label="Name" autocomplete="off" :error="form.errors.name" />
        <div>
          <!-- The description control carries its own accessible name; a <label> can't point at it. -->
          <span class="mb-2 block font-serif text-sm font-medium" aria-hidden="true">Description</span>
          <DescriptionEditor
            id="field-description"
            v-model="form.description"
            label="Description"
            placeholder="Something more?"
          />
        </div>
        <TaskAttributes
          v-model:due-at="form.due_at"
          v-model:due-on="form.due_on"
          v-model:recurrence="form.recurrence"
          v-model:project-id="form.project_id"
          v-model:priority="form.priority"
          v-model:tag-ids="form.tag_ids"
          :task="task"
          :errors="form.errors"
        />
      </div>

      <div class="mt-6 flex flex-wrap items-center gap-3">
        <AppButton v-if="task" variant="danger" size="sm" :disabled="form.processing" @click="deleting = task">
          <IconTrashCan class="size-4" aria-hidden="true" />
          Delete
        </AppButton>
        <div class="ml-auto flex gap-3">
          <AppButton :disabled="form.processing" @click="requestClose">Cancel</AppButton>
          <AppButton
            type="submit"
            variant="primary"
            :loading="form.processing"
            aria-keyshortcuts="Control+Enter Meta+Enter"
          >
            Save task
          </AppButton>
        </div>
      </div>
    </form>
  </AppModal>

  <UnsavedChangesDialog
    :open="closing || guard.confirming.value"
    description="This task has changes that are not saved yet."
    leave-label="Discard changes"
    @stay="stay"
    @leave="leave"
  />
  <TaskDeleteDialog :task="deleting" @close="deleting = null" />
</template>
