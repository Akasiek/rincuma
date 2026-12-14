<script setup lang="ts">
import { Link } from '@inertiajs/vue3';

const props = defineProps<{
  error: {
    status: number;
    message: string;
  };
}>();

const messages: Record<number, string> = {
  403: "You don't have access to this page.",
  404: "This page doesn't exist.",
  419: 'This page expired. Refresh and try again.',
  500: 'Something went wrong on our side.',
  503: 'Rincuma is down for maintenance.',
};

const message = messages[props.error.status] ?? props.error.message;
</script>

<template>
  <section class="grid gap-4 py-16 text-center">
    <p class="text-6xl font-semibold">{{ error.status }}</p>
    <p>{{ message }}</p>
    <Link href="/" class="underline">Back to the home page</Link>
  </section>
</template>
