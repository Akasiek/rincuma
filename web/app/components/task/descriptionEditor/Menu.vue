<script setup lang="ts">
import type { Editor } from "@tiptap/vue-3";
import { BubbleMenu } from "@tiptap/vue-3/menus";

const { editor } = defineProps<{ editor: Editor }>();

const marks = [
  { name: "bold", label: "Bold", icon: "carbon:text-bold" },
  { name: "italic", label: "Italic", icon: "carbon:text-italic" },
  { name: "strike", label: "Strikethrough", icon: "carbon:text-strikethrough" },
  { name: "code", label: "Inline code", icon: "carbon:code" },
];
const buttonClass =
  "flex size-8 cursor-pointer items-center justify-center rounded-md hover:bg-light-highlight-med aria-pressed:bg-light-highlight-med aria-pressed:text-light-pine dark:hover:bg-dark-highlight-med dark:aria-pressed:bg-dark-highlight-med dark:aria-pressed:text-dark-pine";

const linkOpen = ref(false);
const linkUrl = ref("");
const linkInvalid = ref(false);
const linkInput = useTemplateRef<HTMLInputElement>("linkInput");

function toggleMark(name: string) {
  editor.chain().focus().toggleMark(name).run();
}

function openLink() {
  linkUrl.value = editor.getAttributes("link").href ?? "";
  linkInvalid.value = false;
  linkOpen.value = true;
  nextTick(() => linkInput.value?.focus());
}

function closeLink() {
  linkOpen.value = false;
}

/** An empty URL removes the link; anything else must use http, https or mailto. */
function applyLink() {
  const url = linkUrl.value.trim();
  const href = url ? normalizeLink(url) : "";

  if (href && !isAllowedLink(href)) {
    linkInvalid.value = true;
    return;
  }

  const chain = editor.chain().focus().extendMarkRange("link");
  (href ? chain.setLink({ href }) : chain.unsetLink()).run();
  closeLink();
}

function cancelLink() {
  closeLink();
  editor.commands.focus();
}
</script>

<template>
  <BubbleMenu
    :editor="editor"
    :options="{ onHide: closeLink }"
    class="flex items-center gap-0.5 rounded-lg border border-light-highlight-med bg-light-surface p-1 font-sans text-sm shadow-md dark:border-dark-highlight-med dark:bg-dark-surface"
  >
    <div v-if="linkOpen" class="flex items-center gap-1">
      <input
        ref="linkInput"
        v-model="linkUrl"
        type="text"
        inputmode="url"
        aria-label="Link URL"
        placeholder="https://"
        :aria-invalid="linkInvalid"
        class="w-56 rounded-md bg-transparent px-2 py-1 aria-invalid:ring-2 aria-invalid:ring-light-love dark:aria-invalid:ring-dark-love"
        @keydown.enter.prevent="applyLink"
        @keydown.esc.prevent.stop="cancelLink"
        @input="linkInvalid = false"
      />
      <button type="button" aria-label="Apply link" :class="buttonClass" @click="applyLink">
        <Icon name="carbon:checkmark" class="size-4" aria-hidden="true" />
      </button>
    </div>

    <template v-else>
      <button
        v-for="mark in marks"
        :key="mark.name"
        type="button"
        :aria-label="mark.label"
        :aria-pressed="editor.isActive(mark.name)"
        :class="buttonClass"
        @click="toggleMark(mark.name)"
      >
        <Icon :name="mark.icon" class="size-4" aria-hidden="true" />
      </button>
      <button
        type="button"
        aria-label="Link"
        :aria-pressed="editor.isActive('link')"
        :class="buttonClass"
        @click="openLink"
      >
        <Icon name="carbon:link" class="size-4" aria-hidden="true" />
      </button>
    </template>
  </BubbleMenu>
</template>
