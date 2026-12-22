<script setup lang="ts">
import { ToggleGroupItem, ToggleGroupRoot } from 'reka-ui';
import { computed, ref } from 'vue';
import AppButton from '@/components/ui/AppButton.vue';
import AppModal from '@/components/ui/AppModal.vue';
import AppSelect from '@/components/ui/AppSelect.vue';
import NumberInput from '@/components/ui/NumberInput.vue';
import { dueReference, ordinals, recurrenceSummary, weekdays, withWeekdays } from '@/lib/recurrence';
import type { RecurrenceEnd, RecurrenceFrequency, RecurrenceRule } from '@/types/task';
import IconRenew from '~icons/carbon/renew';

/** The task's Recurrence rule, `null` when it doesn't repeat. */
const rule = defineModel<RecurrenceRule | null>({ required: true });
const props = defineProps<{
  id: string;
  dueAt: string | null;
  /** Occurrences the series already created, the lowest "Ends after" count. */
  occurrenceCount: number;
  /** Disables the picker and says why. */
  disabledHint?: string;
  describedby?: string;
}>();
const open = ref(false);
const draft = ref<RecurrenceRule>(newRule());
const reference = computed(() => (props.dueAt ? dueReference(props.dueAt) : { weekday: 1, ordinal: 1 }));
const summary = computed(() =>
  rule.value ? recurrenceSummary(withWeekdays(rule.value, reference.value.weekday)) : null,
);
const selectedDays = computed(() => draft.value.weekdays ?? [reference.value.weekday]);
const monthlyMode = computed(() => (draft.value.month_ordinal === null ? 'date' : 'weekday'));
const canApply = computed(() => {
  const { interval, frequency, weekdays: days, ends, ends_on, ends_after } = draft.value;
  const validInterval = Number.isInteger(interval) && interval >= 1;
  const hasDays = frequency !== 'weekly' || days === null || days.length > 0;
  const hasEndDate = ends !== 'on' || !!ends_on;
  const validCount = ends !== 'after' || (Number.isInteger(ends_after) && (ends_after ?? 0) >= props.occurrenceCount);

  return validInterval && hasDays && hasEndDate && validCount;
});

const frequencies = [
  { value: 'daily', label: 'Days' },
  { value: 'weekly', label: 'Weeks' },
  { value: 'monthly', label: 'Months' },
];
const endings = [
  { value: 'never', label: 'Never' },
  { value: 'on', label: 'On a date' },
  { value: 'after', label: 'After occurrences' },
];
const monthlyModes = [
  { value: 'date', label: 'Day of the month' },
  { value: 'weekday', label: 'Weekday of the month' },
];
const ordinalOptions = ordinals.map((option) => ({ value: String(option.value), label: option.label }));
const weekdayOptions = weekdays.map((option) => ({ value: String(option.value), label: option.label }));
const inputClass =
  'w-full rounded-md border-2 border-light-highlight-med bg-light-base px-3 py-2 font-sans text-sm dark:border-dark-highlight-med dark:bg-dark-base';

function newRule(): RecurrenceRule {
  return {
    frequency: 'daily',
    interval: 1,
    ends: 'never',
    ends_on: null,
    ends_after: null,
    weekdays: null,
    month_ordinal: null,
    month_weekday: null,
  };
}

function show() {
  const current = rule.value;
  draft.value = current ? { ...current, weekdays: current.weekdays && [...current.weekdays] } : newRule();
  open.value = true;
}

function setFrequency(value: string) {
  draft.value.frequency = value as RecurrenceFrequency;
}

function setEnds(value: string) {
  const ends = value as RecurrenceEnd;
  draft.value.ends = ends;
  draft.value.ends_after = ends === 'after' ? (draft.value.ends_after ?? Math.max(props.occurrenceCount, 2)) : null;
}

function setDays(value: unknown) {
  const days = Array.isArray(value) ? value.filter((day): day is number => typeof day === 'number') : [];
  draft.value.weekdays = days.sort((left, right) => left - right);
}

function setMonthlyMode(value: string) {
  const byWeekday = value === 'weekday';
  draft.value.month_ordinal = byWeekday ? reference.value.ordinal : null;
  draft.value.month_weekday = byWeekday ? reference.value.weekday : null;
}

/** Drops the fields that don't apply, as the server stores them, so an unchanged rule compares equal. */
function applicable(draft: RecurrenceRule): RecurrenceRule {
  const monthlyByWeekday = draft.frequency === 'monthly' && draft.month_ordinal !== null;

  return {
    ...draft,
    ends_on: draft.ends === 'on' ? draft.ends_on : null,
    ends_after: draft.ends === 'after' ? draft.ends_after : null,
    weekdays: draft.frequency === 'weekly' ? draft.weekdays : null,
    month_ordinal: monthlyByWeekday ? draft.month_ordinal : null,
    month_weekday: monthlyByWeekday ? draft.month_weekday : null,
  };
}

function apply() {
  rule.value = applicable(draft.value);
  open.value = false;
}

function remove() {
  rule.value = null;
  open.value = false;
}
</script>

<template>
  <button
    :id="id"
    type="button"
    :disabled="!!disabledHint"
    :title="disabledHint ?? `Repeat: ${summary ?? 'Does not repeat'}`"
    :aria-label="disabledHint ? `Repeat: ${disabledHint}` : `Repeat: ${summary ?? 'Does not repeat'}`"
    :aria-describedby="describedby"
    :class="
      rule
        ? 'bg-light-pine/10 text-light-pine hover:bg-light-pine/20 dark:bg-dark-pine/10 dark:text-dark-pine dark:hover:bg-dark-pine/20'
        : 'text-light-subtle hover:bg-light-highlight-med dark:text-dark-subtle dark:hover:bg-dark-highlight-med'
    "
    class="flex shrink-0 cursor-pointer items-center justify-center rounded-md border-2 border-transparent px-2.5 py-1.5 disabled:cursor-not-allowed disabled:opacity-50"
    @click="show"
  >
    <IconRenew class="size-5 shrink-0" aria-hidden="true" />
  </button>

  <AppModal :open="open" title="Repeat task" @close="open = false">
    <div class="mt-5 flex flex-col gap-4 font-sans text-sm">
      <div>
        <label :for="`${id}-interval`" class="mb-2 block font-serif text-sm font-medium">Repeat every</label>
        <div class="grid grid-cols-2 gap-3">
          <NumberInput :id="`${id}-interval`" v-model="draft.interval" :min="1" />
          <AppSelect
            :model-value="draft.frequency"
            :options="frequencies"
            aria-label="Unit"
            @update:model-value="setFrequency"
          />
        </div>
      </div>

      <div v-if="draft.frequency === 'weekly'">
        <p :id="`${id}-days-label`" class="mb-2 font-serif text-sm font-medium">Repeat on</p>
        <ToggleGroupRoot
          type="multiple"
          :model-value="selectedDays"
          :aria-labelledby="`${id}-days-label`"
          class="grid grid-cols-7 gap-1"
          @update:model-value="setDays"
        >
          <ToggleGroupItem
            v-for="day in weekdays"
            :key="day.value"
            :value="day.value"
            :aria-label="day.label"
            :title="day.label"
            class="cursor-pointer rounded-md border-2 border-light-highlight-med py-2 text-center text-xs data-[state=on]:border-light-pine data-[state=on]:bg-light-pine/10 data-[state=on]:text-light-pine dark:border-dark-highlight-med dark:data-[state=on]:border-dark-pine dark:data-[state=on]:bg-dark-pine/10 dark:data-[state=on]:text-dark-pine"
          >
            {{ day.label.slice(0, 2) }}
          </ToggleGroupItem>
        </ToggleGroupRoot>
        <p v-if="draft.interval > 1" class="mt-1 text-xs text-light-subtle dark:text-dark-subtle">
          Weeks start on Monday. The first due date sets the starting week.
        </p>
      </div>

      <div v-else-if="draft.frequency === 'monthly'" class="flex flex-col gap-3">
        <div>
          <label :for="`${id}-monthly`" class="mb-2 block font-serif text-sm font-medium">Repeat on</label>
          <AppSelect
            :id="`${id}-monthly`"
            :model-value="monthlyMode"
            :options="monthlyModes"
            @update:model-value="setMonthlyMode"
          />
        </div>
        <div v-if="draft.month_ordinal !== null" class="grid grid-cols-2 gap-3">
          <AppSelect
            :model-value="String(draft.month_ordinal)"
            :options="ordinalOptions"
            aria-label="Which"
            @update:model-value="draft.month_ordinal = Number($event)"
          />
          <AppSelect
            :model-value="String(draft.month_weekday)"
            :options="weekdayOptions"
            aria-label="Weekday"
            @update:model-value="draft.month_weekday = Number($event)"
          />
        </div>
        <p v-if="draft.month_ordinal === 5" class="text-xs text-light-subtle dark:text-dark-subtle">
          Months without a fifth occurrence of this weekday are skipped.
        </p>
      </div>

      <div>
        <label :for="`${id}-ends`" class="mb-2 block font-serif text-sm font-medium">Ends</label>
        <div class="grid grid-cols-2 gap-3">
          <AppSelect :id="`${id}-ends`" :model-value="draft.ends" :options="endings" @update:model-value="setEnds" />
          <input
            v-if="draft.ends === 'on'"
            v-model="draft.ends_on"
            type="date"
            aria-label="Last date (inclusive)"
            :class="inputClass"
          />
          <input
            v-else-if="draft.ends === 'after'"
            v-model.number="draft.ends_after"
            type="number"
            :min="occurrenceCount"
            aria-label="Total occurrences"
            :class="inputClass"
          />
        </div>
        <p v-if="draft.ends === 'after'" class="mt-1 text-xs text-light-subtle dark:text-dark-subtle">
          Includes occurrences already created: {{ occurrenceCount }}.
        </p>
      </div>
    </div>

    <div
      class="mt-5 flex flex-wrap items-center gap-2 border-t border-light-highlight-med pt-4 dark:border-dark-highlight-med"
    >
      <AppButton v-if="rule" size="sm" @click="remove">Remove repeat</AppButton>
      <div class="ml-auto flex gap-2">
        <AppButton size="sm" @click="open = false">Cancel</AppButton>
        <AppButton size="sm" variant="primary" :disabled="!canApply" @click="apply">Apply</AppButton>
      </div>
    </div>
  </AppModal>
</template>
