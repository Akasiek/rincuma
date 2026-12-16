<script setup lang="ts">
import { Head } from '@inertiajs/vue3';

defineProps<{ title: string }>();
</script>

<template>
  <Head :title="title" />
  <header class="mb-8">
    <h1 class="text-2xl font-black tracking-tight sm:text-3xl">{{ title }}</h1>
  </header>
</template>
