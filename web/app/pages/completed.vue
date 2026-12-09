<script setup lang="ts">
defineOptions({ name: "CompletedPage" });
useHead({ title: "Completed" });
</script>

<template>
  <TaskWorkspace>
    <TaskList
      title="Completed"
      group-by="completion"
      :filters="{ status: 'completed', sort_by: 'completed_at', order: 'desc' }"
    />
  </TaskWorkspace>
</template>
