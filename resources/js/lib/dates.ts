import { fromDate, getLocalTimeZone, parseDate, toCalendarDate } from '@internationalized/date';
import type { Task } from '@/types/task';

/** The browser's IANA time zone. The server reads the same zone from the `time_zone` cookie. */
export const timeZone = getLocalTimeZone();

type Due = Pick<Task, 'due_at' | 'due_on' | 'completed_at'>;

export function calendarDate(date: Date) {
  return toCalendarDate(fromDate(date, timeZone));
}

/** "Yesterday", "Today" or "Tomorrow", otherwise like "19 Dec", with the year when it isn't this one. */
function formatDay(date: Date, now: Date): string {
  const day = calendarDate(date);
  const offset = day.compare(calendarDate(now));
  if (Math.abs(offset) <= 1) {
    const relative = new Intl.RelativeTimeFormat('en-GB', { numeric: 'auto' }).format(offset, 'day');
    return relative.charAt(0).toUpperCase() + relative.slice(1);
  }

  const year = day.year === calendarDate(now).year ? undefined : 'numeric';
  return new Intl.DateTimeFormat('en-GB', { day: 'numeric', month: 'short', year, timeZone }).format(date);
}

/** Like "Today, 14:00" for a due date with a time, or "Tomorrow" for one without. */
export function formatDue(task: Due, now: Date): string | null {
  if (task.due_at) {
    const date = new Date(task.due_at);
    const time = new Intl.DateTimeFormat('en-GB', { timeStyle: 'short', hourCycle: 'h23', timeZone }).format(date);
    return `${formatDay(date, now)}, ${time}`;
  }

  return task.due_on ? formatDay(parseDate(task.due_on).toDate(timeZone), now) : null;
}

/** A timed task is overdue once its time passes, a date-only task from the following day. */
export function isOverdue(task: Due, now: Date): boolean {
  if (task.completed_at) {
    return false;
  }
  if (task.due_at) {
    return new Date(task.due_at) < now;
  }

  return !!task.due_on && task.due_on < calendarDate(now).toString();
}
