<script setup lang="ts">
import { router, usePage } from '@inertiajs/vue3';
import { computed, ref, watch } from 'vue';
import TaskForm from '@/components/task/TaskForm.vue';
import type { Task } from '@/types/task';

/** Edits the task that `?task=ID` loads into the page's `task` prop. Back, closing, or deleting drops the parameter. */
const page = usePage<{ task?: Task | null }>();
const task = computed(() => page.props.task ?? null);
/** The last edited task, kept while the modal fades out so it doesn't turn into "New task". */
const shownTask = ref<Task | null>(null);

function close() {
  router.visit(page.url.split('?')[0]!, {
    only: ['task'],
    preserveState: true,
    preserveScroll: true,
    replace: true,
  });
}

watch(
  task,
  (current, previous) => {
    shownTask.value = current ?? shownTask.value;
    // A deleted task leaves `?task=ID` behind, and its Undo would redirect there and reopen the editor.
    const deleted = !!previous && !current && page.url.includes('task=');
    if (deleted) {
      close();
    }
  },
  { immediate: true },
);
</script>

<template>
  <TaskForm :open="!!task" :task="shownTask" @close="close" @saved="close" />
</template>
