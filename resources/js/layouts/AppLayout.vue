<script setup lang="ts">
import Header from '@/components/Header.vue';
import StatusMessage from '@/components/StatusMessage.vue';
</script>

<template>
  <Header />

  <main class="mx-auto max-w-2xl px-4 py-8">
    <StatusMessage />
    <slot />
  </main>
</template>
