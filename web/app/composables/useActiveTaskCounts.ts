import type { NavigationSection } from "#shared/types/navigationPreferences";
import { resolveTaskFilters } from "~/utils/taskFilters";

/** Counts Active tasks in each counted Built-in view; refreshes together with task lists. */
export function useActiveTaskCounts() {
  const { countTasks, registerTaskListKey, taskListKeyPrefix } = useTask();
  const { now, timeZone } = useFormattedDateTime(null);

  const queries = computed(() =>
    countedViews.map((view) => {
      const filters = resolveTaskFilters(viewFilters[view], now.value, timeZone.value);
      return { view, query: { ...filters, status: "active" as const } };
    }),
  );
  // The key only changes when a period window moves, so the minute clock does not refetch.
  const key = computed(
    () => `${taskListKeyPrefix.value}:active-counts:${JSON.stringify(queries.value)}`,
  );

  const { data } = useAsyncData(key, async () => {
    registerTaskListKey(key.value);
    const counts = await Promise.all(queries.value.map(({ query }) => countTasks(query)));
    return Object.fromEntries(queries.value.map(({ view }, index) => [view, counts[index]]));
  });

  return computed<Record<string, number>>(() => data.value ?? {});
}

/** Counts Active tasks per Project or Tag id from one shared list of Active tasks. */
export function useDictionaryActiveTaskCounts(section: NavigationSection) {
  const { listTasks, getTaskListKey } = useTask();
  const query = { status: "active" } as const;
  // shortcut: fetches every Active task to tally on the client; add a counts endpoint if lists grow large.
  const { data } = useAsyncData(
    computed(() => getTaskListKey(query)),
    () => listTasks(query),
  );

  return computed(() => {
    const counts = new Map<number, number>();
    for (const task of data.value ?? []) {
      const ids = section === "projects" ? [task.project_id] : task.tag_ids;
      for (const id of ids) {
        if (id !== null) {
          counts.set(id, (counts.get(id) ?? 0) + 1);
        }
      }
    }
    return counts;
  });
}
