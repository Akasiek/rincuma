<script setup lang="ts">
import { router } from '@inertiajs/vue3';
import { EditorContent, useEditor } from '@tiptap/vue-3';
import { useToastManager } from 'reka-ui';
import { computed, ref, watch } from 'vue';
import { checklistProgress, descriptionExtensions } from '@/lib/description';
import type { Task } from '@/types/task';

const { task } = defineProps<{ id: string; task: Task; open: boolean }>();
const toast = useToastManager();
const saving = ref(false);
/** Markdown on screen; runs ahead of `task.description` while a checklist tick saves. */
const shownDescription = ref(task.description);
const checklist = computed(() => checklistProgress(shownDescription.value));

const editor = useEditor({
  content: task.description ?? '',
  contentType: 'markdown',
  editable: false,
  extensions: descriptionExtensions(undefined, () => !saving.value),
  editorProps: { attributes: { class: 'description-content' } },
  onUpdate: ({ editor: current }) => saveChecklist(current.getMarkdown()),
});

function showDescription(description: string | null) {
  shownDescription.value = description;
  editor.value?.commands.setContent(description ?? '', { contentType: 'markdown', emitUpdate: false });
}

/** Read-only Tiptap leaves the document unchanged, so apply the ticked checkbox ourselves. */
function tickChecklistItem(event: Event) {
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
    view.dispatch(view.state.tr.setNodeAttribute(itemPosition, 'checked', checkbox.checked));
  }
}

function saveChecklist(description: string) {
  shownDescription.value = description;
  saving.value = true;
  router.put(
    `/tasks/${task.id}/description`,
    { description },
    {
      preserveScroll: true,
      preserveState: true,
      onError: revert,
      onNetworkError: revert,
      onFinish: () => {
        saving.value = false;
      },
    },
  );
}

function revert() {
  showDescription(task.description);
  toast.add({ title: 'Could not update the checklist', description: 'Please try again.', status: 'error' });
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
      <EditorContent :editor="editor" @change="tickChecklistItem" />
    </div>
  </Transition>
</template>
