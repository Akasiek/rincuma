<script setup lang="ts">
import { Head } from '@inertiajs/vue3';

defineProps<{ title: string }>();
</script>

<template>
  <Head :title="title" />
  <header class="mb-8">
    <div class="flex items-center gap-3">
      <slot name="before" />
      <h1 class="min-w-0 text-2xl font-black tracking-tight break-words sm:text-3xl">{{ title }}</h1>
      <slot />
    </div>
    <slot name="below" />
  </header>
</template>
