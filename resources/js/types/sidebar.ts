import type { SidebarItem } from './dictionary';

// Shared as `sidebar` by src/http/middleware/handle_inertia_requests.rs.
// Settings are missing until the user saves one, and null when unset after that.
export type Sidebar = {
  projects_open?: boolean | null;
  tags_open?: boolean | null;
  default_view?: string | null;
  built_in_view_order?: string[] | null;
  hidden_built_in_views?: string[] | null;
  projects: SidebarItem[];
  tags: SidebarItem[];
  /** Active task counts of the built-in views, by view. #18 adds the other views. */
  counts: Partial<Record<string, number>>;
};
