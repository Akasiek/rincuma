<script setup lang="ts">
import { computed } from 'vue';
import TaskDuePicker from '@/components/task/TaskDuePicker.vue';
import TaskPrioritySelect from '@/components/task/TaskPrioritySelect.vue';
import TaskProjectSelect from '@/components/task/TaskProjectSelect.vue';
import TaskRepeatPicker from '@/components/task/TaskRepeatPicker.vue';
import TaskTagSelect from '@/components/task/TaskTagSelect.vue';
import { activeRecurrenceRule } from '@/lib/recurrence';
import type { Priority, RecurrenceRule, Task } from '@/types/task';

type Field = 'due_at' | 'due_on' | 'recurrence' | 'project_id' | 'priority' | 'tag_ids';

/** The task form's row of compact chips: due date, repeat, project, tags and priority. */
const props = defineProps<{
  /** Prefixes the chip ids as `${formId}-${field}`, so the error card can focus them. */
  formId: string;
  /** The edited task, whose archived project stays selectable. */
  task: Task | null;
  errors: Partial<Record<Field, string>>;
  errorSummaryId: string;
}>();
const dueAt = defineModel<string | null>('dueAt', { required: true });
const dueOn = defineModel<string | null>('dueOn', { required: true });
const recurrence = defineModel<RecurrenceRule | null>('recurrence', { required: true });
const projectId = defineModel<number | null>('projectId', { required: true });
const priority = defineModel<Priority>('priority', { required: true });
const tagIds = defineModel<number[]>('tagIds', { required: true });
const occurrenceCount = computed(() => props.task?.series?.occurrence_count ?? 1);
/** A completed or inactive occurrence can't change its series' rule. */
const repeatLocked = computed(() => !!props.task?.series && !activeRecurrenceRule(props.task));
/** Why the repeat can't change, by the same rules as `apply_rule` in src/http/recurrence.rs. */
const repeatHint = computed(() => {
  const completed = !!props.task?.completed_at;
  const noDueTime = !dueAt.value;
  if (completed) {
    return 'Reopen this task to change its repeat.';
  }
  if (repeatLocked.value) {
    return "Only the active occurrence's repeat can be changed.";
  }

  return noDueTime ? 'Set a due time to repeat this task.' : undefined;
});
const dateNoticeId = computed(() => `${props.formId}-date-notice`);
/** The series keeps its schedule when only one occurrence moves. */
const showDateNotice = computed(() => {
  const staysInSeries = !!props.task?.series && (!!recurrence.value || repeatLocked.value);
  const savedDueAt = props.task?.due_at ?? '';
  // Compared as times: the picker and the server format the same moment differently.
  const dateChanged = !!dueAt.value && Date.parse(dueAt.value) !== Date.parse(savedDueAt);

  return staysInSeries && dateChanged;
});
const dueDescribedby = computed(() => {
  const ids = [describedby('due_at', 'due_on'), showDateNotice.value && dateNoticeId.value];

  return ids.filter(Boolean).join(' ') || undefined;
});

function describedby(...fields: Field[]) {
  return fields.some((field) => props.errors[field]) ? props.errorSummaryId : undefined;
}
</script>

<template>
  <div class="mt-3 flex w-full min-w-0 flex-wrap items-center gap-1.5">
    <TaskDuePicker
      :id="`${formId}-due_at`"
      v-model:due-at="dueAt"
      v-model:due-on="dueOn"
      :repeating="!!recurrence"
      :describedby="dueDescribedby"
    />
    <TaskRepeatPicker
      :id="`${formId}-recurrence`"
      v-model="recurrence"
      :due-at="dueAt"
      :occurrence-count="occurrenceCount"
      :disabled-hint="repeatHint"
      :describedby="describedby('recurrence')"
    />
    <TaskProjectSelect
      :id="`${formId}-project_id`"
      v-model="projectId"
      class="min-w-0"
      :retained="task?.project"
      :invalid="!!errors.project_id"
      :describedby="describedby('project_id')"
    />
    <TaskTagSelect
      :id="`${formId}-tag_ids`"
      v-model="tagIds"
      class="max-w-48 min-w-0"
      :invalid="!!errors.tag_ids"
      :describedby="describedby('tag_ids')"
    />
    <TaskPrioritySelect
      :id="`${formId}-priority`"
      v-model="priority"
      class="max-w-48 min-w-0"
      :invalid="!!errors.priority"
      :describedby="describedby('priority')"
    />
  </div>

  <p
    v-if="showDateNotice"
    :id="dateNoticeId"
    role="status"
    class="mt-2 px-1 font-sans text-xs text-light-subtle dark:text-dark-subtle"
  >
    Changing the date affects only this occurrence.
    <template v-if="!repeatLocked">
      If you also change repeat settings, the new schedule starts from this date.
    </template>
  </p>
</template>
