import type { Project, Tag } from './dictionary';

/** The values match `Priority` in src/models/task.rs. */
export type Priority = 'none' | 'low' | 'medium' | 'high' | 'urgent';

// A task as src/models/task.rs serializes it. Lists load `project` and `tags`; the editor loads `tags`.
export type Task = {
  id: number;
  name: string;
  description: string | null;
  priority: Priority;
  project_id: number | null;
  /** A due date with a time, as an ISO timestamp. At most one of `due_at` and `due_on` is set. */
  due_at: string | null;
  /** A due date without a time, as `YYYY-MM-DD`. */
  due_on: string | null;
  completed_at: string | null;
  project?: Project | null;
  tags: Tag[];
  /** The Task series this task is an Occurrence of. Lists load it. */
  series?: TaskSeries | null;
};

/** The values match `SeriesFrequency` and `SeriesEnd` in src/models/task_series.rs. */
export type RecurrenceFrequency = 'daily' | 'weekly' | 'monthly';
export type RecurrenceEnd = 'never' | 'on' | 'after';

/** A Recurrence rule as the task form sends it; `null` fields don't apply to the rule. */
export type RecurrenceRule = {
  frequency: RecurrenceFrequency;
  interval: number;
  ends: RecurrenceEnd;
  /** The last date (inclusive), as `YYYY-MM-DD`. */
  ends_on: string | null;
  ends_after: number | null;
  /** ISO weekdays, Monday is 1. Weekly only; `null` repeats on the due date's weekday. */
  weekdays: number[] | null;
  /** 1 to 5, or -1 for the last. Monthly only; `null` repeats on the due date's day of the month. */
  month_ordinal: number | null;
  month_weekday: number | null;
};

/** A Task series as src/models/task_series.rs serializes it. */
export type TaskSeries = RecurrenceRule & {
  id: number;
  /** The rule's first due date and time in the series' time zone, without an offset. */
  anchor: string;
  latest_task_id: number | null;
  occurrence_count: number;
  stopped_at: string | null;
};

/** A titled section of a task list, grouped by src/helpers/task_group.rs. */
export type TaskGroup = { key: string; label: string; tasks: Task[] };

/** Flashed by src/http/handlers/tasks.rs for the toasts' Undo. */
export type CompletedTask = Pick<Task, 'id' | 'name'>;
export type DeletedTask = Pick<Task, 'id' | 'name'> & { deleted_at: string };
