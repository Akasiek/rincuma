<script setup lang="ts">
import { computed } from 'vue';
import IconChevronDown from '~icons/carbon/chevron-down';

type Option = { value: string; label: string; group?: string };

// Attributes like id belong on the select, so a label's for still points at it.
defineOptions({ inheritAttrs: false });
const props = defineProps<{ options: Option[] }>();
const model = defineModel<string>({ required: true });
/** Consecutive options with the same `group` share an `<optgroup>`; options without one stand alone. */
const groups = computed(() =>
  props.options.reduce<{ label?: string; options: Option[] }[]>((result, option) => {
    const last = result.at(-1);

    if (last && option.group && last.label === option.group) {
      last.options.push(option);
    } else {
      result.push({ label: option.group, options: [option] });
    }

    return result;
  }, []),
);
</script>

<template>
  <div class="relative">
    <select
      v-bind="$attrs"
      v-model="model"
      class="w-full cursor-pointer appearance-none rounded-md border-2 border-light-highlight-med bg-light-surface py-2 pr-10 pl-3 font-serif text-sm dark:border-dark-highlight-med dark:bg-dark-surface"
    >
      <template v-for="group in groups" :key="group.options[0]!.value">
        <optgroup v-if="group.label" :label="group.label">
          <option v-for="option in group.options" :key="option.value" :value="option.value">
            {{ option.label }}
          </option>
        </optgroup>
        <option v-else :value="group.options[0]!.value">{{ group.options[0]!.label }}</option>
      </template>
    </select>
    <IconChevronDown class="pointer-events-none absolute top-1/2 right-3 size-4 -translate-y-1/2" aria-hidden="true" />
  </div>
</template>
