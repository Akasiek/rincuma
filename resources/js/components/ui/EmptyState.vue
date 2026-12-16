<script setup lang="ts">
import type { Component } from 'vue';

defineProps<{ icon: Component; title: string; text: string }>();
</script>

<template>
  <div class="flex flex-col items-center gap-3 px-6 py-16 text-center">
    <component :is="icon" class="size-8 text-light-muted dark:text-dark-muted" aria-hidden="true" />
    <p class="text-lg font-semibold">{{ title }}</p>
    <p class="max-w-sm font-sans text-sm leading-relaxed text-light-subtle dark:text-dark-subtle">{{ text }}</p>
  </div>
</template>
