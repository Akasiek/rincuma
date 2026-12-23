import { computed, shallowRef } from 'vue';
import { emptyQuickAdd, type QuickAddDue, type QuickAddKind } from '@/lib/quickAdd';
import type { Priority, RecurrenceRule } from '@/types/task';

type Fields = {
  due_at: string | null;
  due_on: string | null;
  recurrence: RecurrenceRule | null;
  priority: Priority;
  project_id: number | null;
  tag_ids: number[];
};

/**
 * Lays the name's Quick-add tokens over the task form. The form keeps the values set by hand, which show again once
 * a token is gone. Changing a field here is a change by hand: it wins, and `dropTokens` takes the tokens out of the name.
 */
export function useQuickAddFields(form: Fields, dropTokens: (kind: QuickAddKind, keptTagIds?: number[]) => void) {
  const quickAdd = shallowRef(emptyQuickAdd);
  const due = computed<QuickAddDue>(() => quickAdd.value.due ?? { due_at: form.due_at, due_on: form.due_on });

  function setDue(change: Partial<QuickAddDue>) {
    Object.assign(form, due.value, change);
    dropTokens('date');
  }

  const dueAt = computed({ get: () => due.value.due_at, set: (value) => setDue({ due_at: value }) });
  const dueOn = computed({ get: () => due.value.due_on, set: (value) => setDue({ due_on: value }) });
  const recurrence = computed({
    // Editing a token can take the due time away again, and only a timed task repeats.
    get: () => (dueAt.value ? form.recurrence : null),
    set: (value) => {
      form.recurrence = value;
    },
  });
  const projectId = computed({
    get: () => quickAdd.value.project_id ?? form.project_id,
    set: (value) => {
      form.project_id = value;
      dropTokens('project');
    },
  });
  const priority = computed({
    get: () => quickAdd.value.priority ?? form.priority,
    set: (value) => {
      form.priority = value;
      dropTokens('priority');
    },
  });
  const tagIds = computed({
    get: () => [...new Set([...form.tag_ids, ...quickAdd.value.tag_ids])],
    set: (value) => {
      const onlyTyped = quickAdd.value.tag_ids.filter((id) => !form.tag_ids.includes(id));
      form.tag_ids = value.filter((id) => !onlyTyped.includes(id));
      dropTokens('tag', value);
    },
  });

  /** The fields as the chips show them. */
  function values(): Fields {
    return {
      due_at: dueAt.value,
      due_on: dueOn.value,
      recurrence: recurrence.value,
      priority: priority.value,
      project_id: projectId.value,
      tag_ids: tagIds.value,
    };
  }

  return { quickAdd, dueAt, dueOn, recurrence, projectId, priority, tagIds, values };
}
