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
  completed_at: string | null;
  project?: Project | null;
  tags: Tag[];
};

/** Flashed by src/http/handlers/tasks.rs for the toasts' Undo. */
export type CompletedTask = Pick<Task, 'id' | 'name'>;
export type DeletedTask = Pick<Task, 'id' | 'name'> & { deleted_at: string };
