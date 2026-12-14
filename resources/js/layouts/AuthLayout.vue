<script setup lang="ts">
import StatusMessage from '@/components/StatusMessage.vue';
</script>

<template>
  <main class="mx-auto grid max-w-sm gap-6 px-4 py-12">
    <StatusMessage />
    <slot />
  </main>
</template>
