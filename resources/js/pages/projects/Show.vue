<script setup lang="ts">
import AppBadge from '@/components/ui/AppBadge.vue';
import ColorDot from '@/components/dictionary/ColorDot.vue';
import PageHeading from '@/components/layout/PageHeading.vue';
import EmptyState from '@/components/ui/EmptyState.vue';
import type { Project } from '@/types/dictionary';
import IconFolder from '~icons/carbon/folder';

defineProps<{ project: Project }>();
</script>

<template>
  <PageHeading :title="project.name">
    <template #before><ColorDot :color="project.color" class="size-3.5" /></template>
    <AppBadge v-if="project.archived_at" size="sm">Archived</AppBadge>
  </PageHeading>
  <!-- #18 adds the task list. -->
  <EmptyState :icon="IconFolder" title="No tasks" text="Tasks you add to this project will show up here." />
</template>
