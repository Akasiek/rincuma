export type NavigationSection = "projects" | "tags";

export interface NavigationPreferences {
  projects_open: boolean | null;
  tags_open: boolean | null;
  default_view: string | null;
  built_in_view_order: string[] | null;
  hidden_built_in_views: string[] | null;
}
