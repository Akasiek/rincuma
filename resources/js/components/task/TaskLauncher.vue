<script setup lang="ts">
import { usePage } from '@inertiajs/vue3';
import { onKeyStroke } from '@vueuse/core';
import { computed, ref } from 'vue';
import TaskForm, { type TaskDefaults } from '@/components/task/TaskForm.vue';
import IconAdd from '~icons/carbon/add';

/** The floating "Add task" button and its C shortcut. */
const page = usePage();
const open = ref(false);

/** A project or tag page starts the task in it; an archived project isn't preselected, since saving would reject it. */
const defaults = computed<TaskDefaults>(() => {
  const [, section, value] = page.url.split('?')[0]!.split('/');
  const id = Number(value);
  const projectIsOpen = section === 'projects' && !!page.props.sidebar?.projects.some((project) => project.id === id);

  return { project_id: projectIsOpen ? id : null, tag_ids: section === 'tags' && id ? [id] : [] };
});

onKeyStroke(
  ['c', 'C'],
  (event) => {
    const ignored = [event.ctrlKey, event.metaKey, event.altKey, event.isComposing, event.defaultPrevented].some(
      Boolean,
    );
    const target = event.target;
    const editing =
      target instanceof HTMLElement &&
      (target.isContentEditable || !!target.closest('input, textarea, select, [role="textbox"]'));
    const dialogOpen = !!document.querySelector('[role="dialog"][data-state="open"], [role="alertdialog"]');

    if (ignored || editing || dialogOpen || open.value) {
      return;
    }

    event.preventDefault();
    open.value = true;
  },
  { dedupe: true },
);
</script>

<template>
  <button
    type="button"
    aria-keyshortcuts="C"
    class="fixed right-[calc(1.5rem+env(safe-area-inset-right))] bottom-[calc(1.5rem+env(safe-area-inset-bottom))] z-30 flex cursor-pointer items-center gap-2 rounded-md border-2 border-transparent bg-light-pine px-4 py-3 font-serif text-light-base shadow-lg transition duration-160 ease-(--ease-out-strong) hover:brightness-110 active:scale-97 motion-reduce:active:scale-100 dark:bg-dark-pine dark:text-dark-text"
    @click="open = true"
  >
    <IconAdd class="size-6" aria-hidden="true" />
    <span>Add task</span>
    <kbd class="ml-1 rounded-sm border border-current/40 px-1.5 font-sans text-xs" aria-hidden="true">C</kbd>
  </button>
  <TaskForm :open="open" :task="null" :defaults="defaults" @close="open = false" @saved="open = false" />
</template>
