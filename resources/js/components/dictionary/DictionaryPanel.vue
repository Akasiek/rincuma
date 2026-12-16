<script setup lang="ts">
import { router } from '@inertiajs/vue3';
import { computed, ref } from 'vue';
import DeleteDialog from '@/components/dictionary/DeleteDialog.vue';
import DictionaryForm from '@/components/dictionary/DictionaryForm.vue';
import DictionaryList from '@/components/dictionary/DictionaryList.vue';
import AppBadge from '@/components/ui/AppBadge.vue';
import AppButton from '@/components/ui/AppButton.vue';
import EmptyState from '@/components/ui/EmptyState.vue';
import type { DictionaryKind, Project, Tag } from '@/types/dictionary';
import IconAdd from '~icons/carbon/add';
import IconFolder from '~icons/carbon/folder';
import IconTag from '~icons/carbon/tag';

/** The Projects or Tags settings tab. */
const props = defineProps<{ kind: DictionaryKind; records: (Project | Tag)[] }>();
const formOpen = ref(false);
const editing = ref<Project | Tag | null>(null);
const deleting = ref<Project | Tag | null>(null);
const title = computed(() => (props.kind === 'project' ? 'Projects' : 'Tags'));
const icon = computed(() => (props.kind === 'project' ? IconFolder : IconTag));

function create() {
  editing.value = null;
  formOpen.value = true;
}

function edit(record: Project | Tag) {
  editing.value = record;
  formOpen.value = true;
}

function toggleArchived(project: Project) {
  router.put(
    `/projects/${project.id}/archived`,
    { archived: !project.archived_at },
    { preserveScroll: true, preserveState: true },
  );
}
</script>

<template>
  <section :aria-labelledby="`${kind}-settings-title`">
    <div class="mb-6 flex flex-wrap items-center justify-between gap-4">
      <div>
        <div class="flex items-center gap-2.5">
          <h2 :id="`${kind}-settings-title`" class="text-xl font-bold">{{ title }}</h2>
          <AppBadge class="tabular-nums">{{ records.length }}</AppBadge>
        </div>
        <p class="mt-2 font-sans text-sm text-light-subtle dark:text-dark-subtle">
          {{ kind === 'project' ? 'Organize related tasks into projects.' : 'Keep your tasks organized with labels.' }}
        </p>
      </div>
      <AppButton variant="primary" @click="create">
        <IconAdd class="size-4" aria-hidden="true" />
        New {{ kind }}
      </AppButton>
    </div>

    <DictionaryList
      v-if="records.length"
      :kind="kind"
      :records="records"
      @edit="edit"
      @delete="deleting = $event"
      @archive="toggleArchived"
    />
    <EmptyState
      v-else
      :icon="icon"
      :title="`No ${title.toLowerCase()} yet`"
      :text="`Create your first ${kind} to get started.`"
      class="rounded-lg border border-dashed border-light-highlight-med dark:border-dark-highlight-med"
    />

    <DictionaryForm :kind="kind" :open="formOpen" :record="editing" @close="formOpen = false" />
    <DeleteDialog :kind="kind" :record="deleting" @close="deleting = null" />
  </section>
</template>
