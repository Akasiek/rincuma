<script setup lang="ts">
import DictionaryRow from '@/components/dictionary/DictionaryRow.vue';
import type { DictionaryKind, Project, Tag } from '@/types/dictionary';

defineProps<{ kind: DictionaryKind; records: (Project | Tag)[] }>();
const emit = defineEmits<{
  edit: [record: Project | Tag];
  delete: [record: Project | Tag];
  archive: [project: Project];
}>();
</script>

<template>
  <div
    class="overflow-hidden rounded-lg border border-light-highlight-med bg-light-surface dark:border-dark-highlight-med dark:bg-dark-surface"
  >
    <ul class="divide-y divide-light-highlight-med dark:divide-dark-highlight-med">
      <DictionaryRow
        v-for="record in records"
        :key="record.id"
        :kind="kind"
        :record="record"
        @edit="emit('edit', $event)"
        @delete="emit('delete', $event)"
        @archive="emit('archive', $event)"
      />
    </ul>
  </div>
</template>
