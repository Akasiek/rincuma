<script setup lang="ts">
import { computed } from 'vue';
import { recurrenceSummary } from '@/lib/recurrence';
import type { RecurrenceRule } from '@/types/task';
import IconRenew from '~icons/carbon/renew';

/** A task card's repeat label, like "Every 2 weeks on Monday, Friday". */
const { rule } = defineProps<{ rule: RecurrenceRule }>();
const summary = computed(() => recurrenceSummary(rule));
</script>

<template>
  <span class="inline-flex items-center gap-1 font-sans">
    <IconRenew class="size-3 shrink-0" aria-hidden="true" />
    <span class="sr-only">Repeats:</span>
    {{ summary }}
  </span>
</template>
