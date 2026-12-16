<script setup lang="ts">
defineProps<{ color: string | null }>();
</script>

<template>
  <span
    :style="{ backgroundColor: color ?? undefined }"
    class="shrink-0 rounded-full bg-light-muted dark:bg-dark-muted"
    aria-hidden="true"
  />
</template>
