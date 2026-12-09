import type { Project } from "#shared/types/project";
import type { Tag } from "#shared/types/tag";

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
