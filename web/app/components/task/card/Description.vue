<script setup lang="ts">
import type { Task } from "#shared/types/task";
import { EditorContent, useEditor } from "@tiptap/vue-3";
import { useToastManager } from "reka-ui";

const { task } = defineProps<{ id: string; task: Task; open: boolean }>();
const emit = defineEmits<{ updated: [task: Task] }>();
const { updateTask } = useTask();
const toast = useToastManager();
const saving = ref(false);
/** Markdown on screen; runs ahead of `task.description` while a checklist toggle saves. */
const shownDescription = ref(task.description);
const checklist = computed(() => checklistProgress(shownDescription.value));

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
  shownDescription.value = description;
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
  shownDescription.value = description;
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
  <!-- Opening fades in briefly since Details is toggled often; closing snaps so the list closes up at once. -->
  <Transition
    enter-active-class="transition-opacity duration-120 ease-(--ease-out-strong)"
    enter-from-class="opacity-0"
  >
    <div
      v-show="open"
      :id="id"
      data-task-description
      class="mt-2.5 max-w-2xl cursor-auto rounded-lg border border-light-highlight-med px-3.5 py-3 text-sm leading-relaxed wrap-anywhere text-light-text/80 dark:border-dark-highlight-med dark:text-dark-text/80"
    >
      <div
        v-if="checklist"
        class="mb-3 h-1 overflow-hidden rounded-full bg-light-highlight-med dark:bg-dark-highlight-med"
        aria-hidden="true"
      >
        <div
          class="h-full origin-left bg-light-pine transition-transform duration-200 ease-(--ease-out-strong) motion-reduce:transition-none dark:bg-dark-foam"
          :style="{ transform: `scaleX(${checklist.done / checklist.total})` }"
        />
      </div>
      <EditorContent :editor="editor" @change="toggleChecklistItem" />
    </div>
  </Transition>
</template>
