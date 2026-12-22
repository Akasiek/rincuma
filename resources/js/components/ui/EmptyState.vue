<script setup lang="ts">
import type { Component } from 'vue';

defineProps<{ icon: Component; title: string; text: string }>();
</script>

<template>
  <div class="flex flex-col items-center px-6 py-12 text-center">
    <span
      class="mb-4 flex size-11 items-center justify-center rounded-xl bg-light-highlight-low text-light-subtle dark:bg-dark-highlight-low dark:text-dark-subtle"
      aria-hidden="true"
    >
      <component :is="icon" class="size-6" />
    </span>
    <h3 class="font-semibold">{{ title }}</h3>
    <p class="mt-1 font-sans text-sm text-light-subtle dark:text-dark-subtle">{{ text }}</p>
  </div>
</template>
