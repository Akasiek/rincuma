import type { RecurrenceRule, Task } from '@/types/task';

export const weekdays = [
  { value: 1, label: 'Monday' },
  { value: 2, label: 'Tuesday' },
  { value: 3, label: 'Wednesday' },
  { value: 4, label: 'Thursday' },
  { value: 5, label: 'Friday' },
  { value: 6, label: 'Saturday' },
  { value: 7, label: 'Sunday' },
];

export const ordinals = [
  { value: 1, label: 'First' },
  { value: 2, label: 'Second' },
  { value: 3, label: 'Third' },
  { value: 4, label: 'Fourth' },
  { value: 5, label: 'Fifth' },
  { value: -1, label: 'Last' },
];

const units = { daily: 'day', weekly: 'week', monthly: 'month' };

/** The rule of an active Occurrence. Other occurrences can't change their series' rule. */
export function activeRecurrenceRule(task: Task): RecurrenceRule | null {
  const series = task.series;
  const isActive = !!series && !series.stopped_at && !task.completed_at && series.latest_task_id === task.id;
  if (!isActive) {
    return null;
  }

  const { frequency, interval, ends, ends_on, ends_after, weekdays, month_ordinal, month_weekday } = series;
  const rule = { frequency, interval, ends, ends_on, ends_after, weekdays, month_ordinal, month_weekday };
  return withWeekdays(rule, dueReference(series.anchor).weekday);
}

/** Names the day of a plain weekly rule: the server stores no weekdays when only the first due date's one repeats. */
export function withWeekdays(rule: RecurrenceRule, weekday: number): RecurrenceRule {
  const isPlainWeekly = rule.frequency === 'weekly' && !rule.weekdays;

  return isPlainWeekly ? { ...rule, weekdays: [weekday] } : rule;
}

/** Like "Every 2 weeks on Monday, Wednesday" or "Every month on the last Friday". */
export function recurrenceSummary(rule: RecurrenceRule): string {
  const unit = units[rule.frequency];
  const every = rule.interval === 1 ? `Every ${unit}` : `Every ${rule.interval} ${unit}s`;

  if (rule.weekdays) {
    const days = weekdays.filter((day) => rule.weekdays?.includes(day.value)).map((day) => day.label);
    return `${every} on ${days.join(', ')}`;
  }
  if (rule.month_ordinal && rule.month_weekday) {
    const ordinal = ordinals.find((option) => option.value === rule.month_ordinal)?.label.toLowerCase();
    const weekday = weekdays.find((option) => option.value === rule.month_weekday)?.label;
    return `${every} on the ${ordinal} ${weekday}`;
  }

  return every;
}

/** The due date's ISO weekday and week of the month in the browser's zone, which the series uses too. */
export function dueReference(dueAt: string): { weekday: number; ordinal: number } {
  const date = new Date(dueAt);

  return { weekday: date.getDay() || 7, ordinal: Math.ceil(date.getDate() / 7) };
}
