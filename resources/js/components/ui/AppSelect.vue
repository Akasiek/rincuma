<script setup lang="ts">
import IconChevronDown from '~icons/carbon/chevron-down';

// Attributes like id belong on the select, so a label's for still points at it.
defineOptions({ inheritAttrs: false });
defineProps<{ options: { value: string; label: string }[] }>();
const model = defineModel<string>({ required: true });
</script>

<template>
  <div class="relative">
    <select
      v-bind="$attrs"
      v-model="model"
      class="w-full cursor-pointer appearance-none rounded-md border-2 border-light-highlight-med bg-light-surface py-2 pr-10 pl-3 font-serif text-sm dark:border-dark-highlight-med dark:bg-dark-surface"
    >
      <option v-for="option in options" :key="option.value" :value="option.value">
        {{ option.label }}
      </option>
    </select>
    <IconChevronDown class="pointer-events-none absolute top-1/2 right-3 size-4 -translate-y-1/2" aria-hidden="true" />
  </div>
</template>
