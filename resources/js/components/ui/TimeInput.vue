<script setup lang="ts">
import { TimeFieldInput, TimeFieldRoot, type TimeValue } from 'reka-ui';

/** A 24-hour time field, edited hour and minute apart. Empty while either is missing. */
const model = defineModel<TimeValue>();
defineProps<{ label: string; describedby?: string; invalid?: boolean }>();
</script>

<template>
  <TimeFieldRoot
    v-model="model"
    v-slot="{ segments }"
    :hour-cycle="24"
    granularity="minute"
    locale="en-GB"
    :aria-label="label"
    :aria-describedby="describedby"
    :aria-invalid="invalid || undefined"
    class="flex shrink-0 items-center justify-center rounded-md border-2 border-light-highlight-med px-3 py-2 dark:border-dark-highlight-med"
  >
    <TimeFieldInput
      v-for="segment in segments"
      :key="segment.part"
      :part="segment.part"
      class="rounded-sm px-0.5 font-sans tabular-nums focus:bg-light-highlight-med dark:focus:bg-dark-highlight-med"
    >
      {{ segment.value }}
    </TimeFieldInput>
  </TimeFieldRoot>
</template>
