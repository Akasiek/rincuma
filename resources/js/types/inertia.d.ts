import type { Sidebar } from './sidebar';
import type { CompletedTask, DeletedTask } from './task';

// Props shared on every page by src/http/middleware/handle_inertia_requests.rs.
declare module '@inertiajs/core' {
  export interface InertiaConfig {
    sharedPageProps: {
      name: string;
      registration_enabled: boolean;
      auth: { user: { email: string } | null };
      sidebar: Sidebar | null;
    };
    flashDataType: {
      toast?: string;
      /** The id of a project or tag a request just created. */
      created_id?: number;
      task_completed?: CompletedTask;
      task_deleted?: DeletedTask;
    };
  }
}

export {};
