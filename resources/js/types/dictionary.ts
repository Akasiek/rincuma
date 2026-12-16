// Projects and tags as src/models/project.rs and src/models/tag.rs serialize them.
export type Project = {
  id: number;
  name: string;
  description: string | null;
  color: string | null;
  archived_at: string | null;
};

export type Tag = {
  id: number;
  name: string;
  color: string | null;
};

export type DictionaryKind = 'project' | 'tag';

/** A project or tag as the sidebar gets it. */
export type NavigationItem = Pick<Tag, 'id' | 'name' | 'color'>;
