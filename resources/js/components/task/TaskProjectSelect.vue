<script setup lang="ts">
import { usePage } from '@inertiajs/vue3';
import { computed, ref } from 'vue';
import ColorDot from '@/components/dictionary/ColorDot.vue';
import DictionaryForm from '@/components/dictionary/DictionaryForm.vue';
import ChipSelect, { type ChipValue } from '@/components/ui/ChipSelect.vue';
import type { Project } from '@/types/dictionary';
import IconFolder from '~icons/carbon/folder';

/** The task form's project chip, tinted with the project's colour. It can create a project and select it. */
const props = defineProps<{
  id: string;
  /** The edited task's project, which stays selectable after it's archived. */
  retained?: Project | null;
  invalid?: boolean;
  describedby?: string;
}>();
const model = defineModel<number | null>({ required: true });
const page = usePage();
const creating = ref(false);

const projects = computed(() => {
  const open = (page.props.sidebar?.projects ?? []).map(({ id, name, color }) => ({ id, name, color }));
  const retained = props.retained;
  const keepsArchived = retained && !open.some((project) => project.id === retained.id);

  return keepsArchived ? [...open, { ...retained, name: `${retained.name} (archived)` }] : open;
});
const options = computed(() => [
  { value: null, label: 'No project' },
  ...projects.value.map((project) => ({ value: project.id, label: project.name })),
]);
const selected = computed(() => projects.value.find((project) => project.id === model.value));
const toneClass = computed(() =>
  model.value === null ? 'text-light-subtle dark:text-dark-subtle' : 'text-light-iris dark:text-dark-iris',
);
const triggerStyle = computed(() =>
  model.value === null
    ? undefined
    : {
        color: selected.value?.color || undefined,
        '--select-trigger-background': 'color-mix(in srgb, currentColor 10%, transparent)',
        '--select-trigger-hover-background': 'color-mix(in srgb, currentColor 20%, transparent)',
      },
);

function colorOf(value: ChipValue) {
  return projects.value.find((project) => project.id === value)?.color ?? null;
}

function update(value: ChipValue | ChipValue[]) {
  if (value === null || typeof value === 'number') {
    model.value = value;
  }
}
</script>

<template>
  <div class="min-w-0">
    <ChipSelect
      :id="id"
      :invalid="invalid"
      :describedby="describedby"
      compact
      label="Project"
      placeholder="No project"
      create-label="Create project…"
      :model-value="model"
      :options="options"
      :trigger-class="toneClass"
      :trigger-style="triggerStyle"
      @update:model-value="update"
      @create="creating = true"
    >
      <template #trigger>
        <IconFolder class="size-5 shrink-0" aria-hidden="true" />
        <span v-if="selected" class="min-w-0 truncate text-light-text dark:text-dark-text">{{ selected.name }}</span>
      </template>
      <template #option-icon="{ option }">
        <ColorDot
          v-if="colorOf(option.value)"
          :color="colorOf(option.value)"
          class="mr-2 size-2.5 ring-1 ring-black/10 dark:ring-white/20"
        />
      </template>
    </ChipSelect>
    <DictionaryForm
      kind="project"
      :open="creating"
      :record="null"
      @close="creating = false"
      @created="model = $event"
    />
  </div>
</template>
