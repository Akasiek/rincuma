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
};

/** A titled section of a task list, grouped by src/helpers/task_group.rs. */
export type TaskGroup = { key: string; label: string; tasks: Task[] };

/** Flashed by src/http/handlers/tasks.rs for the toasts' Undo. */
export type CompletedTask = Pick<Task, 'id' | 'name'>;
export type DeletedTask = Pick<Task, 'id' | 'name'> & { deleted_at: string };
