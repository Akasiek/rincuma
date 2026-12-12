<script setup lang="ts">
defineOptions({ name: "NextSevenDaysPage" });
useHead({ title: "Next 7 days" });
</script>

<template>
  <TaskWorkspace>
    <TaskList
      title="Next 7 days"
      :filters="{
        period: 'next-seven-days',
        include_overdue: true,
        sort_by: 'due_at',
        order: 'asc',
      }"
    />
  </TaskWorkspace>
</template>
