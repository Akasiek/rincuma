<script setup lang="ts">
import Header from '@/components/Header.vue';
import Toasts from '@/components/Toasts.vue';
</script>

<template>
  <Header />

  <main class="mx-auto max-w-2xl px-4 py-8">
    <slot />
  </main>

  <Toasts />
</template>
