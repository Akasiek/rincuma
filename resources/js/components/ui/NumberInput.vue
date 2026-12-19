<script setup lang="ts">
import { NumberFieldDecrement, NumberFieldIncrement, NumberFieldInput, NumberFieldRoot } from 'reka-ui';
import IconAdd from '~icons/carbon/add';
import IconSubtract from '~icons/carbon/subtract';

/** A whole-number field with − and + buttons. `id` goes on the input, so a label's `for` points at it. */
const model = defineModel<number | null>({ required: true });
const { step = 1 } = defineProps<{
  id: string;
  min?: number;
  max?: number;
  step?: number;
  disabled?: boolean;
  invalid?: boolean;
  describedby?: string;
}>();
</script>

<template>
  <NumberFieldRoot
    v-model="model"
    :min="min"
    :max="max"
    :step="step"
    :disabled="disabled"
    :format-options="{ useGrouping: false }"
    disable-wheel-change
    :class="
      invalid ? 'border-light-love dark:border-dark-love' : 'border-light-highlight-med dark:border-dark-highlight-med'
    "
    class="flex items-center overflow-hidden rounded-md border-2 bg-light-base font-sans text-sm dark:bg-dark-base"
  >
    <NumberFieldDecrement
      class="flex shrink-0 cursor-pointer items-center justify-center self-stretch p-2.5 hover:bg-light-highlight-med disabled:cursor-not-allowed disabled:opacity-50 dark:hover:bg-dark-highlight-med"
    >
      <IconSubtract class="size-4" aria-hidden="true" />
    </NumberFieldDecrement>
    <NumberFieldInput
      :id="id"
      :aria-invalid="invalid"
      :aria-describedby="describedby"
      class="w-full min-w-0 bg-transparent py-2.5 text-center disabled:cursor-not-allowed disabled:opacity-50"
    />
    <NumberFieldIncrement
      class="flex shrink-0 cursor-pointer items-center justify-center self-stretch p-2.5 hover:bg-light-highlight-med disabled:cursor-not-allowed disabled:opacity-50 dark:hover:bg-dark-highlight-med"
    >
      <IconAdd class="size-4" aria-hidden="true" />
    </NumberFieldIncrement>
  </NumberFieldRoot>
</template>
