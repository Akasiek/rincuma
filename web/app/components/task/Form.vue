<script setup lang="ts">
import type { SaveTaskRequest } from "#shared/types/task";
import { validateRecurrence } from "~/utils/taskRecurrence";
import { taskFormValues } from "~/utils/taskForm";

const {
  formId,
  errorSummaryId,
  submitTask,
  initialValues,
  recurrenceReadonly,
  occurrenceCount,
  recurrenceAnchor,
  recurringTask,
} = defineProps<{
  initialValues?: SaveTaskRequest;
  recurrenceReadonly?: boolean;
  occurrenceCount?: number;
  recurrenceAnchor?: string;
  recurringTask?: boolean;
  formId: string;
  errorSummaryId: string;
  submitTask: (values: SaveTaskRequest) => Promise<void>;
}>();

const emit = defineEmits<{
  submitStart: [];
  dirty: [dirty: boolean];
  errors: [errors: { fieldId?: string; message: string }[]];
  submitting: [submitting: boolean];
}>();

const fieldLabels: Record<keyof SaveTaskRequest, string> = {
  name: "Name",
  description: "Description",
  due_at: "Date and time",
  due_on: "Date",
  priority: "Priority",
  project_id: "Project",
  parent_id: "Parent task",
  tag_ids: "Tags",
  recurrence: "Repeat",
};

const fieldValidation = {
  validateOnBlur: false,
  validateOnChange: false,
  validateOnInput: false,
  validateOnModelUpdate: false,
};

const { handleSubmit, defineField, errors, errorBag, isSubmitting, meta, values } =
  useForm<SaveTaskRequest>({
    validateOnMount: false,
    validationSchema: {
      recurrence: (value: SaveTaskRequest["recurrence"]) =>
        validateRecurrence(value, values.due_at, occurrenceCount),
      name: (value: string) => {
        const name = value?.trim() ?? "";
        if (!name) {
          return "Enter a task name.";
        }
        if (new TextEncoder().encode(name).length > 255) {
          return "Task name must not exceed 255 bytes.";
        }
        return true;
      },
    },
    initialValues: taskFormValues(initialValues),
  });

const [recurrence] = defineField("recurrence", fieldValidation);
const [dueAt] = defineField("due_at", fieldValidation);
const [dueOn] = defineField("due_on", fieldValidation);
const showOccurrenceDateNotice = computed(
  () =>
    recurringTask &&
    !!dueAt.value &&
    dueAt.value !== initialValues?.due_at &&
    (!!recurrence.value || recurrenceReadonly),
);
const [projectId] = defineField("project_id", fieldValidation);
const [tagIds] = defineField("tag_ids", fieldValidation);
const [priority] = defineField("priority", fieldValidation);
const [description] = defineField("description", fieldValidation);

const errorMessages = computed<{ fieldId?: string; message: string }[]>(() => {
  const messages: { fieldId?: string; message: string }[] = Object.entries(errorBag.value).flatMap(
    ([field, fieldErrors]) =>
      (fieldErrors ?? []).map((message) => ({
        fieldId: `${formId}-${field}`,
        message: `${fieldLabels[field as keyof SaveTaskRequest] ?? field}: ${message}`,
      })),
  );
  return messages;
});

watch(errorMessages, (messages) => emit("errors", messages), { immediate: true });
watch(isSubmitting, (submitting) => emit("submitting", submitting), { immediate: true });

watch(
  () => meta.value.dirty,
  (dirty) => emit("dirty", dirty),
  { immediate: true },
);

const submit = handleSubmit((values) => submitTask(taskFormValues(values)));

function onSubmit(event: Event) {
  if (isSubmitting.value) {
    event.preventDefault();
    return;
  }
  emit("submitStart");
  return submit(event);
}

// Capture phase: Tiptap maps Mod-Enter to a hard break, so stop the event before it reaches the editor.
function submitOnModEnter(event: KeyboardEvent) {
  const isModEnter = event.key === "Enter" && (event.ctrlKey || event.metaKey);
  if (!isModEnter || event.isComposing) {
    return;
  }
  event.preventDefault();
  event.stopPropagation();
  (event.currentTarget as HTMLFormElement).requestSubmit();
}
</script>

<template>
  <form
    :id="formId"
    novalidate
    :aria-busy="isSubmitting"
    @submit="onSubmit"
    @keydown.capture="submitOnModEnter"
    class="flex flex-col rounded-md bg-light-base p-4 pb-6 dark:bg-dark-base"
  >
    <fieldset :disabled="isSubmitting" class="contents">
      <Field v-slot="{ componentField }" v-bind="fieldValidation" name="name" label="Name">
        <FormInput
          v-bind="componentField"
          :id="`${formId}-name`"
          variant="task"
          aria-label="Name"
          :invalid="!!errors.name"
          :aria-describedby="errors.name ? errorSummaryId : undefined"
          placeholder="Task name..."
        />
      </Field>

      <TaskDescriptionEditor
        :id="`${formId}-description`"
        v-model="description"
        label="Description"
        placeholder="Something more?"
        :invalid="!!errors.description"
        :describedby="errors.description ? errorSummaryId : undefined"
      />
      <div class="mt-3 flex w-full min-w-0 flex-wrap items-center gap-1.5">
        <TimeDatePicker
          v-model="dueAt"
          v-model:date="dueOn"
          :time-required="!!recurrence"
          compact
          :describedby="showOccurrenceDateNotice ? `${formId}-due-at-notice` : undefined"
        />
        <TaskRecurrencePicker
          v-if="!recurrenceReadonly"
          v-model="recurrence"
          :id="`${formId}-recurrence`"
          :due-at="dueAt"
          :occurrence-count="occurrenceCount"
          :anchor="recurrenceAnchor"
          :disabled="isSubmitting || (!dueAt && !recurrence)"
          disabled-hint="Set a time to repeat"
          :invalid="!!errors.recurrence"
          :describedby="errors.recurrence ? errorSummaryId : undefined"
        />
        <ProjectSelect
          v-model="projectId"
          class="min-w-0"
          :id="`${formId}-project_id`"
          :retained-project-id="initialValues?.project_id"
          compact
          :disabled="isSubmitting"
          :invalid="!!errors.project_id"
          :describedby="errors.project_id ? errorSummaryId : undefined"
        />
        <TagSelect
          v-model="tagIds"
          class="max-w-48 min-w-0"
          :id="`${formId}-tag_ids`"
          compact
          :disabled="isSubmitting"
          :invalid="!!errors.tag_ids"
          :describedby="errors.tag_ids ? errorSummaryId : undefined"
        />
        <TaskPrioritySelect
          v-model="priority"
          class="max-w-48 min-w-0"
          :id="`${formId}-priority`"
          compact
          :disabled="isSubmitting"
          :invalid="!!errors.priority"
          :describedby="errors.priority ? errorSummaryId : undefined"
        />
      </div>

      <p
        v-if="showOccurrenceDateNotice"
        :id="`${formId}-due-at-notice`"
        role="status"
        class="mt-2 px-1 font-sans text-xs text-light-subtle dark:text-dark-subtle"
      >
        Changing the date affects only this occurrence.
        <template v-if="!recurrenceReadonly">
          If you also change repeat settings, the new schedule starts from this date.
        </template>
      </p>
    </fieldset>
  </form>
</template>
