<script setup lang="ts">
import { computed } from 'vue';
import AppBadge from '@/components/ui/AppBadge.vue';
import { descriptionPreview } from '@/lib/description';
import type { DictionaryKind, Project, Tag } from '@/types/dictionary';
import IconArchive from '~icons/carbon/archive';
import IconEdit from '~icons/carbon/edit';
import IconFolder from '~icons/carbon/folder';
import IconTag from '~icons/carbon/tag';
import IconTask from '~icons/carbon/task';
import IconTrashCan from '~icons/carbon/trash-can';
import IconUnarchive from '~icons/carbon/document-import';

const props = defineProps<{ kind: DictionaryKind; record: Project | Tag }>();
const emit = defineEmits<{
  edit: [record: Project | Tag];
  delete: [record: Project | Tag];
  archive: [project: Project];
}>();

const actionClass =
  'flex min-h-9 min-w-9 cursor-pointer items-center justify-center gap-1.5 rounded-md px-2 font-sans text-xs text-light-subtle transition-colors hover:bg-light-highlight-med hover:text-light-text dark:text-dark-subtle dark:hover:bg-dark-highlight-med dark:hover:text-dark-text';
const project = computed(() => ('archived_at' in props.record ? props.record : null));
const preview = computed(() => descriptionPreview(project.value?.description ?? null));
const taskCount = computed(() => props.record.tasks_count ?? 0);
const archiveLabel = computed(() => (project.value?.archived_at ? 'Unarchive' : 'Archive'));
</script>

<template>
  <li
    class="flex items-center gap-3 px-4 py-3 transition-colors hover:bg-light-base/60 sm:gap-4 dark:hover:bg-dark-base/60"
  >
    <span
      :style="
        record.color
          ? { color: record.color, backgroundColor: 'color-mix(in srgb, currentColor 12%, transparent)' }
          : undefined
      "
      class="flex size-9 shrink-0 items-center justify-center rounded-lg bg-light-highlight-low text-light-subtle dark:bg-dark-highlight-low dark:text-dark-subtle"
      aria-hidden="true"
    >
      <component :is="kind === 'project' ? IconFolder : IconTag" class="size-5" />
    </span>

    <div class="min-w-0 flex-1">
      <div class="flex flex-wrap items-center gap-x-2 gap-y-1">
        <button
          type="button"
          :aria-label="`Edit ${record.name}`"
          class="min-w-0 cursor-pointer text-left font-semibold break-words decoration-light-subtle/50 underline-offset-4 hover:underline dark:decoration-dark-subtle/50"
          @click="emit('edit', record)"
        >
          {{ record.name }}
        </button>
        <span
          class="inline-flex h-6 shrink-0 items-center gap-1.5 rounded-md bg-light-base px-2 font-sans text-xs leading-none text-light-subtle tabular-nums dark:bg-dark-base dark:text-dark-subtle"
          :aria-label="`${taskCount} ${taskCount === 1 ? 'task' : 'tasks'}`"
          title="Includes completed tasks; excludes deleted tasks."
        >
          <IconTask class="block size-3.5 shrink-0" aria-hidden="true" />
          <span class="mt-0.5 inline-flex h-3.5 items-center leading-none">{{ taskCount }}</span>
        </span>
        <AppBadge v-if="project?.archived_at" size="sm">Archived</AppBadge>
      </div>
      <p
        v-if="preview"
        class="mt-0.5 line-clamp-1 font-sans text-xs leading-relaxed break-words text-light-subtle dark:text-dark-subtle"
      >
        {{ preview }}
      </p>
    </div>

    <div class="flex shrink-0 items-center gap-1">
      <button
        type="button"
        :aria-label="`Edit ${record.name}`"
        :title="`Edit ${record.name}`"
        :class="actionClass"
        @click="emit('edit', record)"
      >
        <IconEdit class="size-4" aria-hidden="true" />
        <span class="hidden sm:inline">Edit</span>
      </button>
      <button
        v-if="project"
        type="button"
        :aria-label="`${archiveLabel} ${record.name}`"
        :title="`${archiveLabel} ${record.name}`"
        :class="actionClass"
        @click="emit('archive', project)"
      >
        <component :is="project.archived_at ? IconUnarchive : IconArchive" class="size-4" aria-hidden="true" />
        <span class="hidden sm:inline">{{ archiveLabel }}</span>
      </button>
      <button
        type="button"
        :aria-label="`Delete ${record.name}`"
        :title="`Delete ${record.name}`"
        class="flex min-h-9 min-w-9 cursor-pointer items-center justify-center gap-1.5 rounded-md px-2 font-sans text-xs text-light-love transition-colors hover:bg-light-love/10 dark:text-dark-love dark:hover:bg-dark-love/10"
        @click="emit('delete', record)"
      >
        <IconTrashCan class="size-4" aria-hidden="true" />
        <span class="hidden sm:inline">Delete</span>
      </button>
    </div>
  </li>
</template>
