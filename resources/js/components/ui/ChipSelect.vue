<script setup lang="ts">
import {
  Label,
  SelectContent,
  SelectGroup,
  SelectItem,
  SelectItemIndicator,
  SelectItemText,
  SelectLabel,
  SelectPortal,
  SelectRoot,
  SelectTrigger,
  SelectValue,
  SelectViewport,
} from 'reka-ui';
import { computed, ref, useId, type CSSProperties } from 'vue';
import IconAdd from '~icons/carbon/add';
import IconCheckmark from '~icons/carbon/checkmark';
import IconChevronDown from '~icons/carbon/chevron-down';

export type ChipValue = string | number | null;
export type ChipOption = { value: ChipValue; label: string; group?: string; disabled?: boolean };

/** A popover select. `compact` turns the trigger into a chip that shows the `trigger` slot instead of the value. */
const props = defineProps<{
  id: string;
  label: string;
  hideLabel?: boolean;
  modelValue: ChipValue | ChipValue[];
  options: ChipOption[];
  multiple?: boolean;
  placeholder?: string;
  disabled?: boolean;
  invalid?: boolean;
  describedby?: string;
  compact?: boolean;
  triggerClass?: string;
  triggerStyle?: CSSProperties;
  /** Adds a last option that asks to create a new one instead of selecting. */
  createLabel?: string;
}>();
const emit = defineEmits<{ 'update:modelValue': [value: ChipValue | ChipValue[]]; create: [] }>();
const open = ref(false);
const createValue = `${useId()}-create`;
let creating = false;

const selectedLabels = computed(() => {
  const values = Array.isArray(props.modelValue) ? props.modelValue : [props.modelValue];

  return props.options
    .filter((option) => values.includes(option.value))
    .map((option) => option.label)
    .join(', ');
});
const optionGroups = computed(() => {
  const groups = new Map<string, ChipOption[]>();
  for (const option of props.options) {
    const label = option.group ?? '';
    groups.set(label, [...(groups.get(label) ?? []), option]);
  }

  return [...groups].map(([label, options]) => ({ label, options }));
});

function updateValue(value: unknown) {
  const values = Array.isArray(value) ? value : [value];
  if (props.createLabel && values.includes(createValue)) {
    startCreation();
    return;
  }

  emit('update:modelValue', Array.isArray(value) ? value.filter((item) => item !== null) : (value as ChipValue));
}

function startCreation() {
  creating = true;
  open.value = false;
}

/** Creation starts once the select has closed, so the form opens on top of a settled page. */
function onCloseAutoFocus() {
  if (creating) {
    creating = false;
    emit('create');
  }
}
</script>

<template>
  <div class="min-w-0">
    <Label
      v-if="!hideLabel"
      :for="id"
      :class="compact ? 'sr-only' : 'mb-1.5 block font-sans text-xs text-light-subtle dark:text-dark-subtle'"
    >
      {{ label }}
    </Label>
    <SelectRoot
      v-model:open="open"
      :model-value="modelValue"
      :multiple="multiple"
      :disabled="disabled"
      @update:model-value="updateValue"
    >
      <SelectTrigger
        :id="id"
        :aria-invalid="invalid"
        :aria-describedby="describedby"
        :aria-label="compact ? `${label}: ${selectedLabels || placeholder || 'None'}` : undefined"
        :title="`${label}: ${selectedLabels || placeholder}`"
        :style="triggerStyle"
        :class="[
          compact
            ? 'compact-trigger border-transparent px-2.5 py-1.5'
            : 'w-full justify-between border-light-highlight-med px-3 py-2 hover:bg-light-highlight-med dark:border-dark-highlight-med dark:hover:bg-dark-highlight-med',
          triggerClass,
        ]"
        class="relative flex max-w-full min-w-0 cursor-pointer items-center gap-2 rounded-md border-2 text-left font-sans text-sm transition-colors disabled:cursor-not-allowed disabled:opacity-50"
      >
        <slot v-if="compact" name="trigger">
          {{ selectedLabels || placeholder }}
        </slot>
        <span v-if="!compact" class="min-w-0 flex-1 truncate">
          <SelectValue :placeholder="placeholder">{{ selectedLabels || placeholder }}</SelectValue>
        </span>
        <IconChevronDown v-if="!compact" class="size-4 shrink-0" aria-hidden="true" />
      </SelectTrigger>

      <SelectPortal>
        <SelectContent
          position="popper"
          align="start"
          :side-offset="6"
          class="chip-select-content z-60 max-h-(--reka-select-content-available-height) w-(--reka-select-trigger-width) min-w-42 overflow-hidden rounded-md border-2 border-light-highlight-med bg-light-surface font-sans text-sm text-light-text shadow-lg dark:border-dark-highlight-med dark:bg-dark-surface dark:text-dark-text"
          @close-auto-focus="onCloseAutoFocus"
        >
          <SelectViewport class="max-h-64 p-1">
            <SelectGroup v-for="group in optionGroups" :key="group.label">
              <SelectLabel v-if="group.label" class="px-2 pt-2 pb-1 text-xs text-light-subtle dark:text-dark-subtle">
                {{ group.label }}
              </SelectLabel>
              <SelectItem
                v-for="option in group.options"
                :key="option.value ?? 'none'"
                :value="option.value"
                :disabled="option.disabled"
                class="relative flex cursor-pointer items-center rounded-sm py-2 pr-8 pl-2 wrap-anywhere select-none focus-visible:-outline-offset-2 data-disabled:cursor-not-allowed data-disabled:opacity-50 data-highlighted:bg-light-highlight-med dark:data-highlighted:bg-dark-highlight-med"
              >
                <slot name="option-icon" :option="option" />
                <SelectItemText>{{ option.label }}</SelectItemText>
                <SelectItemIndicator class="absolute right-2 flex items-center">
                  <IconCheckmark class="size-4" aria-hidden="true" />
                </SelectItemIndicator>
              </SelectItem>
            </SelectGroup>
            <template v-if="createLabel">
              <hr class="my-1 border border-light-highlight-med dark:border-dark-highlight-med" />
              <SelectItem
                :value="createValue"
                class="mt-1 flex cursor-pointer items-center gap-2 rounded-sm px-2 py-2 text-light-pine select-none data-highlighted:bg-light-highlight-med dark:text-dark-foam dark:data-highlighted:bg-dark-highlight-med"
                @keydown.enter.stop.prevent="startCreation"
              >
                <IconAdd class="size-4 shrink-0" aria-hidden="true" />
                <SelectItemText>{{ createLabel }}</SelectItemText>
              </SelectItem>
            </template>
          </SelectViewport>
        </SelectContent>
      </SelectPortal>
    </SelectRoot>
  </div>
</template>

<style>
/* SelectContent is portaled through fragment roots, so its motion styles must be global. */
.chip-select-content {
  --select-offset-x: 0px;
  --select-offset-y: -6px;
  transform-origin: var(--reka-select-content-transform-origin);
}

.chip-select-content[data-side='top'] {
  --select-offset-y: 6px;
}

.chip-select-content[data-side='left'] {
  --select-offset-x: 6px;
  --select-offset-y: 0px;
}

.chip-select-content[data-side='right'] {
  --select-offset-x: -6px;
  --select-offset-y: 0px;
}

.chip-select-content[data-state='open'] {
  animation: chip-select-in 180ms var(--ease-out-strong);
}

.chip-select-content[data-state='closed'] {
  pointer-events: none;
  animation: chip-select-out 120ms var(--ease-out-strong) forwards;
}

@keyframes chip-select-in {
  from {
    opacity: 0;
    transform: translate(var(--select-offset-x), var(--select-offset-y)) scale(0.98);
  }
  to {
    opacity: 1;
    transform: translate(0, 0) scale(1);
  }
}

@keyframes chip-select-out {
  from {
    opacity: 1;
    transform: translate(0, 0) scale(1);
  }
  to {
    opacity: 0;
    transform: translate(var(--select-offset-x), var(--select-offset-y)) scale(0.98);
  }
}

@media (prefers-reduced-motion: reduce) {
  .chip-select-content[data-state='open'] {
    animation-name: motion-fade-in;
  }

  .chip-select-content[data-state='closed'] {
    animation-name: motion-fade-out;
  }
}
</style>

<style scoped>
.compact-trigger {
  background-color: var(--select-trigger-background, transparent);
}

.compact-trigger:hover {
  background-color: var(--select-trigger-hover-background, var(--color-light-highlight-med));
}

.dark .compact-trigger:hover {
  background-color: var(--select-trigger-hover-background, var(--color-dark-highlight-med));
}
</style>
