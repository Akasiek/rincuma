import type { NavigationItem } from './dictionary';

// Shared as `navigation` by src/http/middleware/handle_inertia_requests.rs.
// Settings are missing until the user saves one, and null when unset after that.
export type Navigation = {
  projects_open?: boolean | null;
  tags_open?: boolean | null;
  default_view?: string | null;
  built_in_view_order?: string[] | null;
  hidden_built_in_views?: string[] | null;
  projects: NavigationItem[];
  tags: NavigationItem[];
};
