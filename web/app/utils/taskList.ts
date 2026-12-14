import type { Task } from "#shared/types/task";
import { parseDate } from "@internationalized/date";
import { formatDate, getCalendarDate, getDayKey } from "./dateTime";

const sectionOrder = new Map<string, number>([
  ["overdue", 0],
  ["unscheduled", 2],
  ["completed", 3],
]);

const relativeDayLabels = new Map([
  [-1, "Yesterday"],
  [0, "Today"],
  [1, "Tomorrow"],
]);

export interface TaskGroup {
  id: string;
  label: string;
  tasks: Task[];
}

export function groupTasks(tasks: Task[], now: Date, timeZone: string): TaskGroup[] {
  const groups = new Map<string, TaskGroup>();
  const today = getDayKey(now, timeZone);

  for (const task of tasks) {
    const section = getTaskSection(task, today, now, timeZone);
    const group = groups.get(section.id);

    if (group) {
      group.tasks.push(task);
    } else {
      groups.set(section.id, { ...section, tasks: [task] });
    }
  }

  return [...groups.values()].sort(compareTaskGroups);
}

export function groupTasksByCompletion(tasks: Task[], now: Date, timeZone: string): TaskGroup[] {
  const groups = new Map<string, TaskGroup>();

  for (const task of tasks.filter((value) => value.completed_at)) {
    const date = new Date(task.completed_at as string);
    const day = getDayKey(date, timeZone);
    const group = groups.get(day);

    if (group) {
      group.tasks.push(task);
    } else {
      groups.set(day, { id: day, label: formatGroupDate(date, now, timeZone), tasks: [task] });
    }
  }

  return [...groups.values()].sort((left, right) => right.id.localeCompare(left.id));
}

function formatGroupDate(date: Date, now: Date, timeZone: string): string {
  const dayOffset = getCalendarDate(date, timeZone).compare(getCalendarDate(now, timeZone));
  const relativeLabel = relativeDayLabels.get(dayOffset);
  const dateLabel = formatDate(date, now, timeZone, {
    weekday: "long",
    day: "numeric",
    month: "long",
  });

  return relativeLabel ? `${relativeLabel}, ${dateLabel}` : dateLabel;
}

function getTaskSection(task: Task, today: string, now: Date, timeZone: string) {
  if (task.completed_at) {
    return { id: "completed", label: "Completed" };
  }

  const date = getDueDate(task, timeZone);
  if (!date) {
    return { id: "unscheduled", label: "No date" };
  }

  const day = task.due_on ?? getDayKey(date, timeZone);
  if (day < today) {
    return { id: "overdue", label: "Overdue" };
  }

  return { id: day, label: formatGroupDate(date, now, timeZone) };
}

/** A date-only Due date counts as the start of its day in the viewer's time zone. */
function getDueDate(task: Task, timeZone: string): Date | null {
  if (task.due_at) {
    return new Date(task.due_at);
  }

  return task.due_on ? parseDate(task.due_on).toDate(timeZone) : null;
}

function compareTaskGroups(left: TaskGroup, right: TaskGroup): number {
  const orderDifference = getSectionOrder(left.id) - getSectionOrder(right.id);

  return orderDifference !== 0 ? orderDifference : left.id.localeCompare(right.id);
}

function getSectionOrder(id: string): number {
  return sectionOrder.get(id) ?? 1;
}
