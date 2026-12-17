// Projects and tags as src/models/project.rs and src/models/tag.rs serialize them.
export type Project = {
  id: number;
  name: string;
  description: string | null;
  color: string | null;
  archived_at: string | null;
  /** Tasks that aren't deleted, in the Settings list. */
  tasks_count?: number;
};

export type Tag = {
  id: number;
  name: string;
  color: string | null;
  /** Tasks that aren't deleted, in the Settings list. */
  tasks_count?: number;
};

export type DictionaryKind = 'project' | 'tag';

/** A project or tag as the sidebar gets it, with its active task count. */
export type SidebarItem = Pick<Tag, 'id' | 'name' | 'color'> & { count: number };
