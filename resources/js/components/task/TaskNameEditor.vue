<script setup lang="ts">
import { usePage } from '@inertiajs/vue3';
import type { SuggestionKeyDownProps, SuggestionProps } from '@tiptap/suggestion';
import { EditorContent, useEditor } from '@tiptap/vue-3';
import { computed, nextTick, ref, shallowRef, useTemplateRef, watch } from 'vue';
import ColorDot from '@/components/dictionary/ColorDot.vue';
import type { QuickAdd, QuickAddItem, QuickAddKind } from '@/lib/quickAdd';
import {
  closeSuggestions,
  dropTokens,
  nameDocument,
  quickAddExtensions,
  quickAddOf,
  refreshQuickAdd,
  type QuickAddTrigger,
} from '@/lib/quickAddEditor';

/** The new-task form's name field. It highlights Quick-add tokens and completes project and tag names. */
const props = defineProps<{ id: string; disabled: boolean; invalid: boolean; describedby?: string }>();
/** The name as typed, with its tokens. */
const name = defineModel<string>({ required: true });
const quickAdd = defineModel<QuickAdd>('quickAdd', { required: true });
const page = usePage();
const list = useTemplateRef<HTMLElement>('list');
const suggestion = shallowRef<{ trigger: QuickAddTrigger; props: SuggestionProps<QuickAddItem, QuickAddItem> }>();
const highlighted = ref(0);

const listId = `${props.id}-suggestions`;
const projects = computed<QuickAddItem[]>(() => page.props.sidebar?.projects ?? []);
const tags = computed<QuickAddItem[]>(() => page.props.sidebar?.tags ?? []);
const matches = computed(() => {
  if (!suggestion.value) {
    return [];
  }

  const items = suggestion.value.trigger === '~' ? projects.value : tags.value;
  const query = suggestion.value.props.query.toLowerCase();

  return items.filter((item) => item.name.toLowerCase().includes(query));
});
const listOpen = computed(() => matches.value.length > 0);
const editorProps = computed(() => ({
  attributes: {
    id: props.id,
    role: 'combobox',
    'aria-label': 'Name',
    'aria-autocomplete': 'list',
    'aria-haspopup': 'listbox',
    'aria-expanded': String(listOpen.value),
    'aria-controls': listId,
    'aria-disabled': String(props.disabled),
    ...(listOpen.value && { 'aria-activedescendant': optionId(highlighted.value) }),
    ...(props.invalid && { 'aria-invalid': 'true' }),
    ...(props.describedby && { 'aria-describedby': props.describedby }),
    class:
      'task-name-content w-full rounded-md p-4 font-serif text-2xl font-semibold wrap-anywhere aria-disabled:cursor-not-allowed aria-disabled:opacity-50 aria-invalid:ring-2 aria-invalid:ring-light-love dark:aria-invalid:ring-dark-love',
  },
}));

const editor = useEditor({
  content: nameDocument(name.value),
  extensions: quickAddExtensions({
    placeholder: 'Task name...',
    items: () => ({ projects: projects.value, tags: tags.value }),
    renderSuggestions,
  }),
  editorProps: editorProps.value,
  onTransaction: ({ editor: current }) => {
    name.value = current.state.doc.textContent;
    quickAdd.value = quickAddOf(current);
  },
  onBlur: ({ editor: current }) => closeSuggestions(current),
});

watch(editorProps, (value) => editor.value?.setOptions({ editorProps: value }));
watch(
  () => props.disabled,
  (disabled) => editor.value?.setEditable(!disabled, false),
);
watch([projects, tags], () => editor.value && refreshQuickAdd(editor.value));
watch(name, (value) => {
  if (value !== editor.value?.state.doc.textContent) {
    editor.value?.commands.setContent(nameDocument(value));
  }
});

defineExpose({
  dropTokens: (kind: QuickAddKind, keptTagIds?: number[]) => editor.value && dropTokens(editor.value, kind, keptTagIds),
});

function optionId(index: number) {
  return `${listId}-${index}`;
}

function renderSuggestions(trigger: QuickAddTrigger) {
  let unmountList: (() => void) | undefined;

  return () => ({
    onStart: (suggestionProps: SuggestionProps<QuickAddItem, QuickAddItem>) => {
      unmountList = list.value ? suggestionProps.mount(list.value) : undefined;
    },
    onUpdate: (suggestionProps: SuggestionProps<QuickAddItem, QuickAddItem>) => {
      suggestion.value = { trigger, props: suggestionProps };
      highlighted.value = 0;
    },
    onExit: () => {
      unmountList?.();
      // The other trigger's list may have opened first.
      if (suggestion.value?.trigger === trigger) {
        suggestion.value = undefined;
      }
    },
    onKeyDown: handleListKey,
  });
}

function handleListKey({ event }: SuggestionKeyDownProps): boolean {
  if (!listOpen.value) {
    return false;
  }
  if (event.key === 'Escape') {
    // Only the list closes: keep the event from the modal.
    event.stopPropagation();
    return true;
  }
  if (event.key === 'ArrowDown' || event.key === 'ArrowUp') {
    moveHighlight(event.key === 'ArrowDown' ? 1 : -1);
    return true;
  }

  const picks = event.key === 'Enter' || (event.key === 'Tab' && !event.shiftKey);
  if (picks) {
    pick(matches.value[highlighted.value]!);
  }

  return picks;
}

async function moveHighlight(step: number) {
  const count = matches.value.length;
  highlighted.value = (highlighted.value + step + count) % count;
  await nextTick();
  document.getElementById(optionId(highlighted.value))?.scrollIntoView({ block: 'nearest' });
}

function pick(item: QuickAddItem) {
  suggestion.value?.props.command(item);
}
</script>

<template>
  <EditorContent :editor="editor" />

  <!-- Outside the card, which clips its content. -->
  <Teleport defer to=".task-modal">
    <ul
      v-show="listOpen"
      :id="listId"
      ref="list"
      role="listbox"
      :aria-label="suggestion?.trigger === '#' ? 'Tags' : 'Projects'"
      class="absolute z-30 max-h-64 max-w-[min(20rem,100vw-1rem)] min-w-42 overflow-y-auto rounded-md border-2 border-light-highlight-med bg-light-surface p-1 font-sans text-sm text-light-text shadow-lg dark:border-dark-highlight-med dark:bg-dark-surface dark:text-dark-text"
      @mousedown.prevent
    >
      <li
        v-for="(item, index) in matches"
        :id="optionId(index)"
        :key="item.id"
        role="option"
        :aria-selected="index === highlighted"
        class="flex cursor-pointer items-center rounded-sm p-2 wrap-anywhere select-none aria-selected:bg-light-highlight-med dark:aria-selected:bg-dark-highlight-med"
        @mousemove="highlighted = index"
        @click="pick(item)"
      >
        <ColorDot :color="item.color" class="mr-2 size-2.5 ring-1 ring-black/10 dark:ring-white/20" />
        {{ item.name }}
      </li>
    </ul>
  </Teleport>
</template>

<style>
.task-name-content .quick-add-token {
  background-color: color-mix(in srgb, currentColor 12%, transparent);
}

.task-name-content p.is-editor-empty:first-child::before {
  float: left;
  height: 0;
  pointer-events: none;
  content: attr(data-placeholder);
  opacity: 0.5;
}
</style>
