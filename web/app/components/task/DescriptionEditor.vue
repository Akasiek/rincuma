<script setup lang="ts">
import { EditorContent, useEditor } from "@tiptap/vue-3";

const model = defineModel<string | null>({ default: null });
const {
  id,
  label,
  placeholder,
  invalid = false,
  describedby,
} = defineProps<{
  id: string;
  label: string;
  placeholder?: string;
  invalid?: boolean;
  describedby?: string;
}>();

/** Markdown the editor already shows; lets the model watcher skip echoes of user edits. */
let shownMarkdown = model.value;

const editor = useEditor({
  content: model.value ?? "",
  contentType: "markdown",
  extensions: taskDescriptionExtensions({ placeholder }),
  editorProps: { attributes: editorAttributes() },
  onUpdate: ({ editor: current }) => {
    shownMarkdown = current.isEmpty ? null : current.getMarkdown();
    model.value = shownMarkdown;
  },
});

function editorAttributes(): Record<string, string> {
  const describedbyAttribute: Record<string, string> = describedby
    ? { "aria-describedby": describedby }
    : {};
  return {
    id,
    role: "textbox",
    "aria-multiline": "true",
    "aria-label": label,
    "aria-invalid": String(invalid),
    ...describedbyAttribute,
    class:
      "task-description min-h-26 rounded-md px-4 py-2 font-serif text-base focus-visible:-outline-offset-2 aria-invalid:ring-2 aria-invalid:ring-inset aria-invalid:ring-light-love dark:aria-invalid:ring-dark-love",
  };
}

watch(
  () => [invalid, describedby],
  () => editor.value?.setOptions({ editorProps: { attributes: editorAttributes() } }),
);

watch(model, (value) => {
  if (value === shownMarkdown) {
    return;
  }
  shownMarkdown = value;
  editor.value?.commands.setContent(value ?? "", { contentType: "markdown", emitUpdate: false });
});
</script>

<template>
  <div>
    <TaskDescriptionEditorMenu v-if="editor" :editor="editor" />
    <AppScrollArea viewport-class="max-h-80">
      <EditorContent :editor="editor" />
    </AppScrollArea>
  </div>
</template>
