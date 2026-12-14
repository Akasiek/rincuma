import type { TaskFilters, TaskListQuery } from "#shared/types/taskFilters";
import type { TaskPeriod } from "#shared/types/taskFilters";
import { getCalendarDate } from "./dateTime";

const periodDays: Record<TaskPeriod, number> = {
  today: 1,
  "next-seven-days": 7,
  "next-thirty-days": 30,
};

export function resolveTaskFilters(
  filters: TaskFilters,
  now: Date,
  timeZone: string,
): TaskListQuery {
  const { period, ...query } = filters;
  if (!period) {
    return query;
  }

  const start = getCalendarDate(now, timeZone);
  const end = start.add({ days: periodDays[period] });

  return {
    ...query,
    due_from: start.toDate(timeZone).toISOString(),
    due_before: end.toDate(timeZone).toISOString(),
    time_zone: timeZone,
  };
}
