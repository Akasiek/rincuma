<script setup lang="ts">
import { usePage } from '@inertiajs/vue3';
import { computed } from 'vue';
import TaskDuePicker from '@/components/task/TaskDuePicker.vue';
import TaskTagsInput from '@/components/task/TaskTagsInput.vue';
import AppSelect from '@/components/ui/AppSelect.vue';
import { priorityOptions } from '@/lib/priorities';
import type { Priority, Task } from '@/types/task';

/** The task form's due date, project, priority and tags. */
const props = defineProps<{
  /** The edited task, whose archived project stays selectable. */
  task: Task | null;
  errors: Partial<Record<'due_at' | 'due_on' | 'project_id' | 'priority' | 'tag_ids', string>>;
}>();
const dueAt = defineModel<string | null>('dueAt', { required: true });
const dueOn = defineModel<string | null>('dueOn', { required: true });
const projectId = defineModel<number | null>('projectId', { required: true });
const priority = defineModel<Priority>('priority', { required: true });
const tagIds = defineModel<number[]>('tagIds', { required: true });
const page = usePage();
const dueError = computed(() => props.errors.due_at ?? props.errors.due_on);

/** Open projects, plus an archived one the edited task already has, since it may stay. */
const projectOptions = computed(() => {
  const projects = page.props.sidebar?.projects ?? [];
  const current = props.task?.project;
  const keepsArchived = current && !projects.some((project) => project.id === current.id);
  const listed = keepsArchived ? [...projects, current] : projects;

  return [
    { value: '', label: 'No project' },
    ...listed.map((project) => ({ value: String(project.id), label: project.name })),
  ];
});
// The selects work with strings.
const projectValue = computed({
  get: () => (projectId.value === null ? '' : String(projectId.value)),
  set: (value: string) => {
    projectId.value = value ? Number(value) : null;
  },
});
const priorityValue = computed({
  get: () => priority.value as string,
  set: (value: string) => {
    priority.value = value as Priority;
  },
});
</script>

<template>
  <div>
    <label for="field-due" class="mb-2 block font-serif text-sm font-medium">Due date</label>
    <TaskDuePicker
      id="field-due"
      v-model:due-at="dueAt"
      v-model:due-on="dueOn"
      :describedby="dueError ? 'field-due-error' : undefined"
    />
    <p
      v-if="dueError"
      id="field-due-error"
      aria-live="polite"
      class="mt-1 font-sans text-xs text-light-love dark:text-dark-love"
    >
      {{ dueError }}
    </p>
  </div>
  <div class="grid gap-5 sm:grid-cols-2">
    <div>
      <label for="field-project_id" class="mb-2 block font-serif text-sm font-medium">Project</label>
      <AppSelect
        id="field-project_id"
        v-model="projectValue"
        :options="projectOptions"
        :aria-invalid="errors.project_id ? true : undefined"
        :aria-describedby="errors.project_id ? 'field-project_id-error' : undefined"
      />
      <p
        v-if="errors.project_id"
        id="field-project_id-error"
        aria-live="polite"
        class="mt-1 font-sans text-xs text-light-love dark:text-dark-love"
      >
        {{ errors.project_id }}
      </p>
    </div>
    <div>
      <label for="field-priority" class="mb-2 block font-serif text-sm font-medium">Priority</label>
      <AppSelect
        id="field-priority"
        v-model="priorityValue"
        :options="priorityOptions"
        :aria-invalid="errors.priority ? true : undefined"
        :aria-describedby="errors.priority ? 'field-priority-error' : undefined"
      />
      <p
        v-if="errors.priority"
        id="field-priority-error"
        aria-live="polite"
        class="mt-1 font-sans text-xs text-light-love dark:text-dark-love"
      >
        {{ errors.priority }}
      </p>
    </div>
  </div>
  <div>
    <span class="mb-2 block font-serif text-sm font-medium" aria-hidden="true">Tags</span>
    <TaskTagsInput
      id="field-tag_ids"
      v-model="tagIds"
      :describedby="errors.tag_ids ? 'field-tag_ids-error' : undefined"
    />
    <p
      v-if="errors.tag_ids"
      id="field-tag_ids-error"
      aria-live="polite"
      class="mt-1 font-sans text-xs text-light-love dark:text-dark-love"
    >
      {{ errors.tag_ids }}
    </p>
  </div>
</template>
