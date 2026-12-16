<script setup lang="ts">
import { Head } from '@inertiajs/vue3';

defineProps<{ title: string; heading: string; description: string }>();
</script>

<template>
  <Head :title="title" />
  <div class="mb-8">
    <h1 class="text-3xl font-semibold tracking-tight sm:text-4xl">{{ heading }}</h1>
    <p class="mt-3 font-sans text-sm leading-6 text-light-subtle dark:text-dark-subtle">{{ description }}</p>
  </div>
</template>
