<script setup lang="ts">
defineOptions({ name: "CompletedPage" });
useHead({ title: "Completed" });
</script>

<template>
  <TaskWorkspace>
    <TaskList title="Completed" group-by="completion" :filters="viewFilters.completed" />
  </TaskWorkspace>
</template>
