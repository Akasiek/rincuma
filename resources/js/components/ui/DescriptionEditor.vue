<script setup lang="ts">
import { EditorContent, useEditor } from '@tiptap/vue-3';
import { watch } from 'vue';
import AppScrollArea from '@/components/ui/AppScrollArea.vue';
import DescriptionEditorMenu from '@/components/ui/DescriptionEditorMenu.vue';
import { descriptionExtensions } from '@/lib/description';

const model = defineModel<string | null>({ default: null });
const {
  id,
  label,
  placeholder,
  variant = 'default',
} = defineProps<{
  id: string;
  label: string;
  placeholder?: string;
  /** `task` drops the border and background, for the task form's paper card. */
  variant?: 'default' | 'task';
}>();
const variantClass = {
  default:
    'rounded-md border-2 border-light-highlight-med bg-light-base px-3 py-2.5 dark:border-dark-highlight-med dark:bg-dark-base',
  task: 'rounded-md px-4 py-2',
};

/** Markdown the editor already shows; lets the model watcher skip echoes of user edits. */
let shownMarkdown = model.value;

const editor = useEditor({
  content: model.value ?? '',
  contentType: 'markdown',
  extensions: descriptionExtensions(placeholder),
  editorProps: {
    attributes: {
      id,
      role: 'textbox',
      'aria-multiline': 'true',
      'aria-label': label,
      class: `description-content min-h-26 font-serif text-base focus-visible:-outline-offset-2 ${variantClass[variant]}`,
    },
  },
  onUpdate: ({ editor: current }) => {
    shownMarkdown = current.isEmpty ? null : current.getMarkdown();
    model.value = shownMarkdown;
  },
});

watch(model, (value) => {
  if (value === shownMarkdown) {
    return;
  }
  shownMarkdown = value;
  editor.value?.commands.setContent(value ?? '', { contentType: 'markdown', emitUpdate: false });
});
</script>

<template>
  <div>
    <DescriptionEditorMenu v-if="editor" :editor="editor" />
    <AppScrollArea class="max-h-80">
      <EditorContent :editor="editor" />
    </AppScrollArea>
  </div>
</template>
