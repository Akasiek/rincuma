<script setup lang="ts">
import { computed } from 'vue';
import EmptyState from '@/components/ui/EmptyState.vue';
import PageHeading from '@/components/layout/PageHeading.vue';
import { builtInViews } from '@/lib/views';

const props = defineProps<{ view: string }>();
const builtInView = computed(() => builtInViews.find((item) => item.value === props.view) ?? builtInViews[0]!);
</script>

<template>
  <PageHeading :title="builtInView.label" />
  <!-- #18 adds the task list. -->
  <EmptyState :icon="builtInView.icon" title="No tasks" text="Tasks you add will show up here." />
</template>
