<script setup lang="ts">
import { CalendarDate, Time, parseDate, toCalendarDateTime, toZoned, type DateValue } from '@internationalized/date';

import {
  CalendarCell,
  CalendarCellTrigger,
  CalendarGrid,
  CalendarGridBody,
  CalendarGridHead,
  CalendarGridRow,
  CalendarHeadCell,
  CalendarHeader,
  CalendarHeading,
  CalendarNext,
  CalendarPrev,
  CalendarRoot,
  TimeFieldInput,
  TimeFieldRoot,
  type TimeValue,
} from 'reka-ui';
import { computed, ref, shallowRef } from 'vue';
import AppButton from '@/components/ui/AppButton.vue';
import AppModal from '@/components/ui/AppModal.vue';
import { useMinuteClock } from '@/composables/useMinuteClock';
import { formatDue, timeZone } from '@/lib/dates';
import IconCalendar from '~icons/carbon/calendar';
import IconChevronLeft from '~icons/carbon/chevron-left';
import IconChevronRight from '~icons/carbon/chevron-right';
import IconClose from '~icons/carbon/close';

/** A due date with a time, as an ISO timestamp. */
const dueAt = defineModel<string | null>('dueAt', { required: true });
/** A due date without a time (`YYYY-MM-DD`), set only when `dueAt` isn't. */
const dueOn = defineModel<string | null>('dueOn', { required: true });
defineProps<{
  id: string;
  describedby?: string;
  /** A repeating task keeps its time: the series needs one. */
  repeating?: boolean;
}>();
const open = ref(false);
const selectedDate = shallowRef<DateValue>();
const selectedTime = shallowRef<TimeValue>();
const includeTime = ref(true);
const error = ref('');
const now = useMinuteClock();
const label = computed(() => formatDue({ due_at: dueAt.value, due_on: dueOn.value, completed_at: null }, now.value));
const hasValue = computed(() => !!dueAt.value || !!dueOn.value);
const canApply = computed(() => !!selectedDate.value && (!includeTime.value || !!selectedTime.value));

function show() {
  error.value = '';
  includeTime.value = !dueOn.value;
  if (dueOn.value) {
    selectedDate.value = parseDate(dueOn.value);
    selectedTime.value = undefined;
  } else {
    const date = dueAt.value ? new Date(dueAt.value) : nextFullHour();
    selectedDate.value = new CalendarDate(date.getFullYear(), date.getMonth() + 1, date.getDate());
    selectedTime.value = new Time(date.getHours(), date.getMinutes());
  }
  open.value = true;
}

function addTime() {
  const date = nextFullHour();
  selectedTime.value = new Time(date.getHours(), date.getMinutes());
  includeTime.value = true;
}

function nextFullHour(): Date {
  const date = new Date();
  const isFullHour = date.getMinutes() === 0;
  date.setMinutes(isFullHour ? 0 : 60, 0, 0);

  return date;
}

function apply() {
  if (!selectedDate.value) {
    return;
  }
  if (!includeTime.value) {
    save(null, selectedDate.value.toString());
    return;
  }
  if (!selectedTime.value) {
    return;
  }

  const time = new Time(selectedTime.value.hour, selectedTime.value.minute);
  try {
    const zoned = toZoned(toCalendarDateTime(selectedDate.value, time), timeZone, 'reject');
    save(zoned.toDate().toISOString(), null);
  } catch {
    error.value = 'This time is ambiguous or skipped by a daylight saving change. Choose another time.';
  }
}

function save(at: string | null, on: string | null) {
  dueAt.value = at;
  dueOn.value = on;
  open.value = false;
}
</script>

<template>
  <button
    :id="id"
    type="button"
    :aria-describedby="describedby"
    :aria-label="label ? `Change due date: ${label}` : 'Set due date'"
    :title="label ?? 'Set due date'"
    class="flex max-w-full min-w-0 cursor-pointer items-center gap-2 rounded-md border-2 border-transparent bg-light-gold/10 px-2.5 py-1.5 text-light-gold transition-colors hover:bg-light-gold/20 dark:bg-dark-gold/10 dark:text-dark-gold dark:hover:bg-dark-gold/20"
    @click="show"
  >
    <IconCalendar class="size-5 shrink-0" aria-hidden="true" />
    <span v-if="label" class="min-w-0 truncate font-sans text-sm text-light-text dark:text-dark-text">{{ label }}</span>
  </button>

  <AppModal :open="open" title="Due date" @close="open = false">
    <div class="mt-5 flex flex-col gap-5">
      <CalendarRoot
        v-model="selectedDate"
        v-slot="{ grid, weekDays }"
        :week-starts-on="1"
        locale="en-GB"
        calendar-label="Date"
        fixed-weeks
        prevent-deselect
        class="min-w-0"
      >
        <CalendarHeader class="mb-3 flex items-center justify-between gap-2">
          <CalendarPrev
            aria-label="Previous month"
            class="cursor-pointer rounded-md p-1.5 hover:bg-light-highlight-med dark:hover:bg-dark-highlight-med"
          >
            <IconChevronLeft class="size-4" aria-hidden="true" />
          </CalendarPrev>
          <CalendarHeading class="text-sm font-bold" />
          <CalendarNext
            aria-label="Next month"
            class="cursor-pointer rounded-md p-1.5 hover:bg-light-highlight-med dark:hover:bg-dark-highlight-med"
          >
            <IconChevronRight class="size-4" aria-hidden="true" />
          </CalendarNext>
        </CalendarHeader>

        <CalendarGrid v-for="month in grid" :key="month.value.toString()" class="w-full table-fixed border-collapse">
          <CalendarGridHead>
            <CalendarGridRow>
              <CalendarHeadCell
                v-for="day in weekDays"
                :key="day"
                class="pb-2 text-xs font-normal text-light-subtle dark:text-dark-subtle"
              >
                {{ day }}
              </CalendarHeadCell>
            </CalendarGridRow>
          </CalendarGridHead>
          <CalendarGridBody>
            <CalendarGridRow v-for="(week, index) in month.rows" :key="index">
              <CalendarCell v-for="day in week" :key="day.toString()" :date="day" class="p-0.5 text-center font-sans">
                <CalendarCellTrigger
                  :day="day"
                  :month="month.value"
                  class="flex h-10 w-full cursor-pointer items-center justify-center rounded-md border border-transparent text-sm hover:bg-light-highlight-med data-[outside-view]:opacity-40 data-[selected]:bg-light-love data-[selected]:text-light-surface data-[today]:border-light-highlight-med data-[today]:font-black dark:hover:bg-dark-highlight-med dark:data-[selected]:bg-dark-love dark:data-[selected]:text-dark-base dark:data-[today]:border-dark-highlight-med"
                />
              </CalendarCell>
            </CalendarGridRow>
          </CalendarGridBody>
        </CalendarGrid>
      </CalendarRoot>

      <div
        class="flex items-center justify-between gap-4 border-t border-light-highlight-med pt-4 dark:border-dark-highlight-med"
      >
        <div class="min-w-0">
          <p class="font-bold">Time</p>
          <p class="mt-1 text-xs break-words text-light-subtle dark:text-dark-subtle">{{ timeZone }}</p>
        </div>
        <div v-if="includeTime" class="flex shrink-0 items-center gap-1">
          <TimeFieldRoot
            v-model="selectedTime"
            v-slot="{ segments }"
            :hour-cycle="24"
            granularity="minute"
            locale="en-GB"
            aria-label="Time"
            class="flex shrink-0 items-center justify-center rounded-md border-2 border-light-highlight-med px-3 py-2 text-xl dark:border-dark-highlight-med"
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
          <button
            v-if="!repeating"
            type="button"
            aria-label="Remove time"
            title="Remove time"
            class="cursor-pointer rounded-md p-1.5 text-light-subtle hover:bg-light-highlight-med dark:text-dark-subtle dark:hover:bg-dark-highlight-med"
            @click="includeTime = false"
          >
            <IconClose class="size-5" aria-hidden="true" />
          </button>
        </div>
        <AppButton v-else size="sm" @click="addTime">Add time</AppButton>
      </div>
      <p v-if="repeating" class="-mt-3 text-right text-xs text-light-subtle dark:text-dark-subtle">
        Remove repeat to clear the time.
      </p>
    </div>

    <p v-if="error" role="alert" class="mt-4 text-sm text-light-love dark:text-dark-love">{{ error }}</p>

    <div
      class="mt-5 flex flex-wrap items-center gap-2 border-t border-light-highlight-med pt-4 dark:border-dark-highlight-med"
    >
      <AppButton v-if="hasValue && !repeating" size="sm" @click="save(null, null)">Clear</AppButton>
      <div class="ml-auto flex gap-2">
        <AppButton size="sm" @click="open = false">Cancel</AppButton>
        <AppButton size="sm" variant="primary" :disabled="!canApply" @click="apply">Apply</AppButton>
      </div>
    </div>
  </AppModal>
</template>
