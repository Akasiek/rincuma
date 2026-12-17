<script setup lang="ts">
// #18 passes the counts of the built-in views other than Inbox.
defineProps<{ count?: number }>();
</script>

<template>
  <span v-if="count" class="shrink-0 font-sans text-xs text-light-subtle tabular-nums dark:text-dark-subtle">
    {{ count }}
    <span class="sr-only">active tasks</span>
  </span>
</template>
