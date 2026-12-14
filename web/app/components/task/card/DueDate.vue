<script setup lang="ts">
import { getDayKey } from "~/utils/dateTime";

const props = defineProps<{ dueAt: string | null; dueOn: string | null; completed: boolean }>();
const { formattedDateTime, now, timeZone } = useFormattedDateTime(
  () => props.dueAt,
  () => props.dueOn,
);

// A date-only Due date becomes overdue on the following day.
const overdue = computed(() => {
  if (props.completed) return false;
  if (props.dueAt) return new Date(props.dueAt).getTime() < now.value.getTime();

  return !!props.dueOn && props.dueOn < getDayKey(now.value, timeZone.value);
});
</script>

<template>
  <time
    :datetime="dueAt ?? dueOn ?? undefined"
    class="inline-flex items-center gap-1 font-sans"
    :class="{
      'text-light-love dark:text-dark-love': overdue,
      'text-light-pine dark:text-dark-foam': !overdue && !completed,
    }"
  >
    <Icon name="carbon:calendar" class="size-3" aria-hidden="true" />
    {{ formattedDateTime }}
  </time>
</template>
