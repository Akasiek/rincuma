<script setup lang="ts">
defineOptions({ name: "NextThirtyDaysPage" });
useHead({ title: "Next 30 days" });
</script>

<template>
  <TaskWorkspace>
    <TaskList title="Next 30 days" :filters="viewFilters['next-thirty-days']" />
  </TaskWorkspace>
</template>
