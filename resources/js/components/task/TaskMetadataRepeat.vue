<script setup lang="ts">
import { computed } from 'vue';
import { recurrenceSummary } from '@/lib/recurrence';
import type { RecurrenceRule } from '@/types/task';
import IconRenew from '~icons/carbon/renew';

/** A task card's repeat badge, like "Every 2 weeks on Mon, Fri". */
const { rule } = defineProps<{ rule: RecurrenceRule }>();
const summary = computed(() => recurrenceSummary(rule));
</script>

<template>
  <span
    :title="`Repeats: ${summary}`"
    class="inline-flex min-w-0 items-center gap-1 text-light-subtle dark:text-dark-subtle"
  >
    <IconRenew class="size-3 shrink-0" aria-hidden="true" />
    <span class="sr-only">Repeats:</span>
    <span class="max-w-40 truncate font-sans">{{ summary }}</span>
  </span>
</template>
