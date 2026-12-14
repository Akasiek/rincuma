import type { TaskPriority } from "./task";

export type TaskStatus = "all" | "active" | "completed" | "overdue" | "upcoming";
export type TaskSort = "name" | "due_at" | "created_at" | "updated_at" | "completed_at";
export type TaskPeriod = "today" | "next-seven-days" | "next-thirty-days";

export interface TaskListQuery {
  status?: TaskStatus;
  project_id?: number;
  without_project?: boolean;
  tag_id?: number;
  priority?: TaskPriority;
  due_from?: string;
  due_before?: string;
  include_overdue?: boolean;
  time_zone?: string;
  sort_by?: TaskSort;
  order?: "asc" | "desc";
}

export interface TaskFilters extends TaskListQuery {
  period?: TaskPeriod;
}
