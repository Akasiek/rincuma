<script setup lang="ts">
defineOptions({ name: "InboxPage" });
useHead({ title: "Inbox" });
</script>

<template>
  <TaskWorkspace>
    <TaskList title="Inbox" :filters="{ status: 'active', without_project: true }" />
  </TaskWorkspace>
</template>
