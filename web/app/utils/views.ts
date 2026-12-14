import type { Project } from "#shared/types/project";
import type { Tag } from "#shared/types/tag";
import type { TaskFilters } from "#shared/types/taskFilters";

export const viewFilters = {
  inbox: { status: "active", without_project: true },
  today: { period: "today", include_overdue: true, sort_by: "due_at", order: "asc" },
  "next-seven-days": {
    period: "next-seven-days",
    include_overdue: true,
    sort_by: "due_at",
    order: "asc",
  },
  "next-thirty-days": {
    period: "next-thirty-days",
    include_overdue: true,
    sort_by: "due_at",
    order: "asc",
  },
  completed: { status: "completed", sort_by: "completed_at", order: "desc" },
} satisfies Record<string, TaskFilters>;

/** Built-in views whose navigation link shows the Active task count. */
export const countedViews = ["inbox", "today", "next-seven-days", "next-thirty-days"] as const;

export const builtInViews = [
  { value: "inbox", to: "/inbox", icon: "carbon:task", label: "Inbox" },
  { value: "today", to: "/today", icon: "carbon:sun", label: "Today" },
  { value: "next-seven-days", to: "/this-week", icon: "carbon:calendar", label: "Next 7 days" },
  {
    value: "next-thirty-days",
    to: "/next-30-days",
    icon: "carbon:calendar-heat-map",
    label: "Next 30 days",
  },
  { value: "completed", to: "/completed", icon: "carbon:checkmark-outline", label: "Completed" },
];

const fallbackView = "inbox";

/** Orders Built-in views by the saved order (unsaved ones keep their default place at the end) and marks hidden ones. */
export function arrangeBuiltInViews(order: string[] | null, hidden: string[] | null) {
  const position = (value: string) => {
    const index = order?.indexOf(value) ?? -1;
    return index === -1 ? builtInViews.length : index;
  };

  return [...builtInViews]
    .sort((left, right) => position(left.value) - position(right.value))
    .map((view) => ({ ...view, hidden: hidden?.includes(view.value) ?? false }));
}

/** Returns the stored Default view, or Inbox when it is unset or its View no longer exists. */
export function resolveDefaultView(view: string | null, projects: Project[], tags: Tag[]): string {
  if (!view) {
    return fallbackView;
  }

  const [kind, id] = view.split(":");
  const viewId = Number(id);
  const isBuiltIn = builtInViews.some((builtIn) => builtIn.value === view);
  const isActiveProject =
    kind === "project" && projects.some((project) => project.id === viewId && !project.archived_at);
  const isTag = kind === "tag" && tags.some((tag) => tag.id === viewId);

  return isBuiltIn || isActiveProject || isTag ? view : fallbackView;
}

export function getViewPath(view: string): string {
  const builtIn = builtInViews.find((item) => item.value === view);
  const [kind, id] = view.split(":");

  return builtIn?.to ?? `/${kind}s/${id}`;
}
