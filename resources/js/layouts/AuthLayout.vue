<script setup lang="ts">
import Toasts from '@/components/Toasts.vue';
</script>

<template>
  <main class="mx-auto grid max-w-sm gap-6 px-4 py-12">
    <slot />
  </main>

  <Toasts />
</template>
