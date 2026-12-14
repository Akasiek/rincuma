<script setup lang="ts">
defineOptions({ name: "TodayPage" });
useHead({ title: "Today" });
</script>

<template>
  <TaskWorkspace>
    <TaskList title="Today" :filters="viewFilters.today" />
  </TaskWorkspace>
</template>
