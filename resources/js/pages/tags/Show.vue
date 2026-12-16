<script setup lang="ts">
import ColorDot from '@/components/dictionary/ColorDot.vue';
import PageHeading from '@/components/layout/PageHeading.vue';
import EmptyState from '@/components/ui/EmptyState.vue';
import type { Tag } from '@/types/dictionary';
import IconTag from '~icons/carbon/tag';

defineProps<{ tag: Tag }>();
</script>

<template>
  <PageHeading :title="tag.name">
    <template #before><ColorDot :color="tag.color" class="size-3.5" /></template>
  </PageHeading>
  <!-- #18 adds the task list. -->
  <EmptyState :icon="IconTag" title="No tasks" text="Tasks with this tag will show up here." />
</template>
