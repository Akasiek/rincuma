<script setup lang="ts">
import {
  CalendarDate,
  Time,
  parseDate,
  toCalendarDateTime,
  toZoned,
  type DateValue,
} from "@internationalized/date";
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
} from "reka-ui";

const dateTime = defineModel<string | null>({ default: null });
/** Date-only Due date (YYYY-MM-DD); set only when `dateTime` is not. */
const dateOnly = defineModel<string | null>("date", { default: null });
defineProps<{ compact?: boolean; describedby?: string; timeRequired?: boolean }>();
const open = ref(false);
const selectedDate = shallowRef<DateValue>();
const selectedTime = shallowRef<TimeValue>();
const includeTime = ref(true);
const error = ref("");
const { formattedDateTime, timeZone } = useFormattedDateTime(dateTime, dateOnly);
const hasValue = computed(() => !!dateTime.value || !!dateOnly.value);

const canApply = computed(
  () => !!selectedDate.value && (!includeTime.value || !!selectedTime.value),
);

watch(open, (isOpen) => {
  if (!isOpen) return;
  error.value = "";
  includeTime.value = !dateOnly.value;
  if (dateOnly.value) {
    selectedDate.value = parseDate(dateOnly.value);
    selectedTime.value = undefined;
    return;
  }

  const date = dateTime.value ? new Date(dateTime.value) : getNextFullHour();
  selectedDate.value = new CalendarDate(date.getFullYear(), date.getMonth() + 1, date.getDate());
  selectedTime.value = new Time(date.getHours(), date.getMinutes());
});

function addTime() {
  const date = getNextFullHour();
  selectedTime.value = new Time(date.getHours(), date.getMinutes());
  includeTime.value = true;
}

function getNextFullHour(): Date {
  const date = new Date();
  const isFullHour = date.getMinutes() === 0;
  date.setMinutes(isFullHour ? 0 : 60, 0, 0);

  return date;
}

function apply() {
  if (!selectedDate.value) return;
  if (!includeTime.value) {
    dateOnly.value = selectedDate.value.toString();
    dateTime.value = null;
    open.value = false;
    return;
  }
  if (!selectedTime.value) return;
  try {
    const calendarDateTime = toCalendarDateTime(
      selectedDate.value,
      new Time(selectedTime.value.hour, selectedTime.value.minute),
    );
    dateTime.value = toZoned(calendarDateTime, timeZone.value, "reject").toDate().toISOString();
    dateOnly.value = null;
    open.value = false;
  } catch {
    error.value =
      "This time is ambiguous or unavailable due to daylight saving. Choose another time.";
  }
}

function clear() {
  dateTime.value = null;
  dateOnly.value = null;
  open.value = false;
}
</script>

<template>
  <AppModal v-model:open="open" title="Date and time" size="sm">
    <template #trigger>
      <button
        type="button"
        :aria-describedby="describedby"
        :title="compact ? formattedDateTime || 'Set date and time' : undefined"
        :aria-label="
          formattedDateTime ? `Change date and time: ${formattedDateTime}` : 'Set date and time'
        "
        :class="
          compact
            ? 'max-w-full min-w-0 bg-light-gold/10 text-light-gold hover:bg-light-gold/20 dark:bg-dark-gold/10 dark:text-dark-gold dark:hover:bg-dark-gold/20'
            : 'hover:bg-light-highlight-med dark:hover:bg-dark-highlight-med'
        "
        class="flex cursor-pointer items-center gap-2 rounded-md border-2 border-transparent px-2.5 py-1.5 transition-colors"
      >
        <Icon name="carbon:calendar" class="size-5 shrink-0" aria-hidden="true" />
        <span
          v-if="formattedDateTime"
          :class="{ 'min-w-0 truncate': compact }"
          class="font-sans text-sm text-light-text dark:text-dark-text"
        >
          {{ formattedDateTime }}
        </span>
      </button>
    </template>

    <div class="p-4 sm:p-6">
      <div class="flex flex-col gap-5">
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
              <Icon name="carbon:chevron-left" class="size-4" aria-hidden="true" />
            </CalendarPrev>
            <CalendarHeading class="text-sm font-bold" />
            <CalendarNext
              aria-label="Next month"
              class="cursor-pointer rounded-md p-1.5 hover:bg-light-highlight-med dark:hover:bg-dark-highlight-med"
            >
              <Icon name="carbon:chevron-right" class="size-4" aria-hidden="true" />
            </CalendarNext>
          </CalendarHeader>

          <CalendarGrid
            v-for="month in grid"
            :key="month.value.toString()"
            class="w-full table-fixed border-collapse"
          >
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
                <CalendarCell
                  v-for="day in week"
                  :key="day.toString()"
                  :date="day"
                  class="p-0.5 text-center font-sans"
                >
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
            <p class="mt-1 text-xs break-words text-light-subtle dark:text-dark-subtle">
              {{ timeZone }}
            </p>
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
              v-if="!timeRequired"
              type="button"
              aria-label="Remove time"
              title="Remove time"
              class="cursor-pointer rounded-md p-1.5 text-light-subtle hover:bg-light-highlight-med dark:text-dark-subtle dark:hover:bg-dark-highlight-med"
              @click="includeTime = false"
            >
              <Icon name="carbon:close" class="size-5" aria-hidden="true" />
            </button>
          </div>
          <Button v-else @click="addTime">Add time</Button>
        </div>
        <p
          v-if="includeTime && timeRequired"
          class="-mt-3 text-xs text-light-subtle dark:text-dark-subtle"
        >
          Remove repeat to clear the time
        </p>
      </div>

      <p v-if="error" role="alert" class="mt-4 text-sm text-light-love dark:text-dark-love">
        {{ error }}
      </p>

      <div
        class="mt-5 flex flex-wrap items-center gap-2 border-t border-light-highlight-med pt-4 dark:border-dark-highlight-med"
      >
        <Button v-if="hasValue" @click="clear">Clear</Button>
        <div class="ml-auto flex gap-2">
          <Button @click="open = false">Cancel</Button>
          <Button :disabled="!canApply" @click="apply">Apply</Button>
        </div>
      </div>
    </div>
  </AppModal>
</template>
