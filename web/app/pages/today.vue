<script setup lang="ts">
defineOptions({ name: "TodayPage" });
useHead({ title: "Today" });
</script>

<template>
  <TaskWorkspace>
    <TaskList
      title="Today"
      :filters="{ period: 'today', include_overdue: true, sort_by: 'due_at', order: 'asc' }"
    />
  </TaskWorkspace>
</template>
