<script setup lang="ts">
import { ToastProvider } from 'reka-ui';
import AuthCard from '@/components/auth/AuthCard.vue';
import AuthHero from '@/components/auth/AuthHero.vue';
import Toasts from '@/components/layout/Toasts.vue';
</script>

<template>
  <ToastProvider :duration="8000">
    <main
      class="mx-auto flex min-h-dvh w-full max-w-lg flex-col justify-center px-5 py-10 sm:px-10 lg:max-w-6xl lg:px-12 lg:py-16"
    >
      <div class="grid items-center gap-10 lg:grid-cols-[1.1fr_1fr] lg:gap-20">
        <AuthHero />
        <AuthCard>
          <slot />
        </AuthCard>
      </div>
    </main>
    <Toasts />
  </ToastProvider>
</template>
