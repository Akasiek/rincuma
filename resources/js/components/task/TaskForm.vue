<script setup lang="ts">
import { useForm } from '@inertiajs/vue3';
import { computed, ref, useId, useTemplateRef, watch } from 'vue';
import TaskAttributes from '@/components/task/TaskAttributes.vue';
import TaskDeleteDialog from '@/components/task/TaskDeleteDialog.vue';
import type { TaskError } from '@/components/task/TaskErrorCard.vue';
import TaskModal from '@/components/task/TaskModal.vue';
import TaskNameEditor from '@/components/task/TaskNameEditor.vue';
import DescriptionEditor from '@/components/ui/DescriptionEditor.vue';
import UnsavedChangesDialog from '@/components/ui/UnsavedChangesDialog.vue';
import { useQuickAddFields } from '@/composables/useQuickAddFields';
import { useUnsavedChangesGuard } from '@/composables/useUnsavedChangesGuard';
import { emptyQuickAdd } from '@/lib/quickAdd';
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
const nameEditor = useTemplateRef('nameEditor');
const { quickAdd, dueAt, dueOn, recurrence, projectId, priority, tagIds, values } = useQuickAddFields(
  form,
  (kind, keptTagIds) => nameEditor.value?.dropTokens(kind, keptTagIds),
);
const closing = ref(false);
const deleting = ref<Task | null>(null);
/** A failed save that isn't about a field, like a lost connection. */
const saveError = ref('');
const guarded = computed(() => (props.open ? form : null));
const guard = useUnsavedChangesGuard([guarded], '/tasks');
const title = computed(() => (props.task ? 'Edit task' : 'New task'));
const formId = useId();
const errorSummaryId = `${formId}-errors`;
const fieldLabels: Record<string, string> = {
  name: 'Name',
  description: 'Description',
  due_at: 'Date and time',
  due_on: 'Date',
  recurrence: 'Repeat',
  priority: 'Priority',
  project_id: 'Project',
  tag_ids: 'Tags',
};
/** Field errors point at their control; a date-only error points at the due chip, which sets both. */
const errors = computed<TaskError[]>(() => {
  const fieldErrors = Object.entries(form.errors).map(([key, message]) => {
    const field = key.split('.')[0]!;
    const control = field === 'due_on' ? 'due_at' : field;

    return { fieldId: `${formId}-${control}`, message: `${fieldLabels[field] ?? field}: ${message}` };
  });

  return saveError.value ? [...fieldErrors, { message: saveError.value }] : fieldErrors;
});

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
  quickAdd.value = emptyQuickAdd;
  saveError.value = '';
}

function submit() {
  if (form.processing) {
    return;
  }

  saveError.value = '';
  const failed = () => {
    saveError.value = 'Save: Could not save the task. Please try again.';
    return false;
  };
  const options = {
    preserveScroll: true,
    preserveState: true,
    onSuccess: () => emit('saved'),
    onHttpException: failed,
    onNetworkError: failed,
    onFinish: () => guard.resume(),
  };

  if (props.task) {
    form.put(`/tasks/${props.task.id}`, options);
  } else {
    form.transform((data) => ({ ...data, ...values(), name: quickAdd.value.name })).post('/tasks', options);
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
  <TaskModal
    :open="open"
    :title="title"
    :form-id="formId"
    :error-summary-id="errorSummaryId"
    :errors="errors"
    :saving="form.processing"
    @close="requestClose"
  >
    <form
      :id="formId"
      novalidate
      :aria-busy="form.processing"
      class="flex flex-col rounded-md bg-light-base p-4 pb-6 dark:bg-dark-base"
      @submit.prevent="submit"
      @keydown.capture="submitOnModEnter"
    >
      <fieldset :disabled="form.processing" class="contents">
        <TaskNameEditor
          v-if="!task"
          :id="`${formId}-name`"
          ref="nameEditor"
          v-model="form.name"
          v-model:quick-add="quickAdd"
          :disabled="form.processing"
          :invalid="!!form.errors.name"
          :describedby="form.errors.name ? errorSummaryId : undefined"
        />
        <input
          v-else
          :id="`${formId}-name`"
          v-model="form.name"
          type="text"
          autocomplete="off"
          aria-label="Name"
          placeholder="Task name..."
          :aria-invalid="form.errors.name ? true : undefined"
          :aria-describedby="form.errors.name ? errorSummaryId : undefined"
          class="w-full rounded-md border-0 bg-transparent p-4 font-serif text-2xl font-semibold disabled:cursor-not-allowed disabled:opacity-50 aria-invalid:ring-2 aria-invalid:ring-light-love dark:aria-invalid:ring-dark-love"
        />
        <DescriptionEditor
          :id="`${formId}-description`"
          v-model="form.description"
          variant="task"
          label="Description"
          placeholder="Something more?"
        />
        <TaskAttributes
          v-model:due-at="dueAt"
          v-model:due-on="dueOn"
          v-model:recurrence="recurrence"
          v-model:project-id="projectId"
          v-model:priority="priority"
          v-model:tag-ids="tagIds"
          :form-id="formId"
          :task="task"
          :errors="form.errors"
          :error-summary-id="errorSummaryId"
        />
      </fieldset>
    </form>

    <template v-if="task" #actions>
      <button
        type="button"
        :disabled="form.processing"
        aria-label="Delete task"
        title="Delete task"
        class="flex size-10 rotate-2 cursor-pointer items-center justify-center rounded-md border-2 border-transparent bg-light-base text-light-love shadow-[0_0_1em_#00000044] transition duration-160 ease-(--ease-out-strong) hover:scale-105 hover:rotate-0 enabled:active:scale-97 disabled:cursor-not-allowed disabled:opacity-50 motion-reduce:active:scale-100 dark:bg-dark-base dark:text-dark-love"
        @click="deleting = task"
      >
        <IconTrashCan class="size-5" aria-hidden="true" />
      </button>
    </template>
  </TaskModal>

  <UnsavedChangesDialog
    :open="closing || guard.confirming.value"
    :saving="guard.saving.value"
    @stay="stay"
    @leave="leave"
  />
  <TaskDeleteDialog :task="deleting" :dirty="form.isDirty" @close="deleting = null" />
</template>
