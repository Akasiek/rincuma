<script setup lang="ts">
const open = ref(false);

onKeyStroke(
  ["c", "C"],
  (event) => {
    const shouldIgnore = [
      event.ctrlKey,
      event.metaKey,
      event.altKey,
      event.isComposing,
      event.defaultPrevented,
    ].some(Boolean);

    if (shouldIgnore || open.value) {
      return;
    }

    const target = event.target;
    const isEditing =
      target instanceof HTMLElement &&
      (target.isContentEditable || target.closest('input, textarea, select, [role="textbox"]'));

    if (isEditing) {
      return;
    }

    if (document.querySelector('[role="dialog"][data-state="open"]')) {
      return;
    }

    event.preventDefault();
    open.value = true;
  },
  { dedupe: true },
);
</script>

<template>
  <TaskCreator v-model:open="open">
    <template #trigger>
      <button
        type="button"
        aria-label="Create task"
        aria-keyshortcuts="C"
        class="fixed right-[calc(1.5rem+env(safe-area-inset-right))] bottom-[calc(1.5rem+env(safe-area-inset-bottom))] z-30 flex cursor-pointer items-center gap-2 rounded-md border-2 border-transparent bg-light-pine px-4 py-3 text-light-base shadow-lg transition duration-160 ease-(--ease-out-strong) hover:brightness-110 active:scale-97 motion-reduce:active:scale-100 dark:bg-dark-pine dark:text-dark-text"
      >
        <Icon name="carbon:add" class="size-6" />
        <span>Add task</span>
        <ShortcutKey shortcut="C" class="ml-1" />
      </button>
    </template>
  </TaskCreator>
</template>
