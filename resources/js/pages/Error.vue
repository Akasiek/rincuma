<script setup lang="ts">
import { Head, Link } from '@inertiajs/vue3';
import AppLogo from '@/components/ui/AppLogo.vue';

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
  <Head :title="String(error.status)" />
  <main class="flex min-h-dvh flex-col items-center justify-center gap-6 px-6 py-16 text-center">
    <AppLogo class="size-10" />
    <p class="text-7xl font-black tracking-tight text-light-pine dark:text-dark-foam">{{ error.status }}</p>
    <p class="max-w-sm font-sans text-sm leading-relaxed text-light-subtle dark:text-dark-subtle">{{ message }}</p>
    <Link
      href="/"
      class="font-sans text-sm font-medium text-light-pine underline-offset-4 hover:underline dark:text-dark-foam"
    >
      Back to Rincuma
    </Link>
  </main>
</template>
