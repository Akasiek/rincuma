<script setup lang="ts">
import { computed } from 'vue';
import ChipSelect, { type ChipValue } from '@/components/ui/ChipSelect.vue';
import { priorities, priorityOptions } from '@/lib/priorities';
import type { Priority } from '@/types/task';
import IconFlag from '~icons/carbon/flag';

/** The task form's priority chip, coloured by the chosen priority. */
const props = defineProps<{ id: string; invalid?: boolean; describedby?: string }>();
const model = defineModel<Priority>({ required: true });
const tinted = {
  '--select-trigger-background': 'color-mix(in srgb, currentColor 10%, transparent)',
  '--select-trigger-hover-background': 'color-mix(in srgb, currentColor 20%, transparent)',
};
const triggerStyle = computed(() => (model.value === 'none' ? undefined : tinted));

function colorOf(value: ChipValue) {
  return priorities[value as Priority]?.color;
}

function update(value: ChipValue | ChipValue[]) {
  if (typeof value === 'string' && value in priorities) {
    model.value = value as Priority;
  }
}
</script>

<template>
  <ChipSelect
    v-bind="props"
    compact
    label="Priority"
    :model-value="model"
    :options="priorityOptions"
    :trigger-class="colorOf(model)"
    :trigger-style="triggerStyle"
    @update:model-value="update"
  >
    <template #trigger>
      <IconFlag class="size-5 shrink-0" aria-hidden="true" />
    </template>
    <template #option-icon="{ option }">
      <IconFlag :class="colorOf(option.value)" class="mr-2 size-4 shrink-0" aria-hidden="true" />
    </template>
  </ChipSelect>
</template>
