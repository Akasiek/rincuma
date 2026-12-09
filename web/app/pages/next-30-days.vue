<script setup lang="ts">
defineOptions({ name: "NextThirtyDaysPage" });
useHead({ title: "Next 30 days" });
</script>

<template>
  <TaskWorkspace>
    <TaskList
      title="Next 30 days"
      :filters="{ period: 'next-thirty-days', sort_by: 'due_at', order: 'asc' }"
    />
  </TaskWorkspace>
</template>
