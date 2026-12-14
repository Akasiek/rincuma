<script setup lang="ts">
defineOptions({ name: "NextSevenDaysPage" });
useHead({ title: "Next 7 days" });
</script>

<template>
  <TaskWorkspace>
    <TaskList title="Next 7 days" :filters="viewFilters['next-seven-days']" />
  </TaskWorkspace>
</template>
