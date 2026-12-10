<script setup lang="ts">
import type { Task } from "#shared/types/task";
import { EditorContent, useEditor } from "@tiptap/vue-3";
import { useToastManager } from "reka-ui";

const { task } = defineProps<{ id: string; task: Task; open: boolean }>();
const emit = defineEmits<{ updated: [task: Task] }>();
const { updateTask } = useTask();
const toast = useToastManager();
const saving = ref(false);

const editor = useEditor({
  content: task.description ?? "",
  contentType: "markdown",
  editable: false,
  extensions: taskDescriptionExtensions({ onReadOnlyChecked: () => !saving.value }),
  editorProps: {
    attributes: { class: "task-description" },
  },
  onUpdate: ({ editor: current }) => saveChecklist(current.getMarkdown()),
});

function showDescription(description: string | null) {
  editor.value?.commands.setContent(description ?? "", {
    contentType: "markdown",
    emitUpdate: false,
  });
}

/** Read-only Tiptap leaves the document unchanged, so apply the toggled checkbox ourselves. */
function toggleChecklistItem(event: Event) {
  const checkbox = event.target as HTMLInputElement;
  const item = checkbox.closest('ul[data-type="taskList"] > li');
  const view = editor.value?.view;
  if (!item || !view || saving.value) {
    return;
  }

  let itemPosition: number | null = null;
  view.state.doc.descendants((_node, position) => {
    itemPosition ??= view.nodeDOM(position) === item ? position : null;
    return itemPosition === null;
  });
  if (itemPosition !== null) {
    view.dispatch(view.state.tr.setNodeAttribute(itemPosition, "checked", checkbox.checked));
  }
}

/** Saves a toggled checklist item; recurrence is omitted so the schedule stays untouched. */
async function saveChecklist(description: string) {
  saving.value = true;
  try {
    const body = { ...taskFormValues(task), description, recurrence: undefined };
    emit("updated", await updateTask(task.id, body));
  } catch {
    showDescription(task.description);
    toast.add({
      title: "Could not update the checklist",
      description: "Please try again.",
      status: "error",
    });
  } finally {
    saving.value = false;
  }
}

watch(
  () => task.description,
  (description) => showDescription(description),
);
</script>

<template>
  <EditorContent
    v-show="open"
    :id="id"
    :editor="editor"
    @change="toggleChecklistItem"
    class="mt-3 border-l-2 border-light-highlight-med py-1 pl-3 text-sm leading-relaxed wrap-anywhere text-light-subtle dark:border-dark-highlight-med dark:text-dark-subtle"
  />
</template>
