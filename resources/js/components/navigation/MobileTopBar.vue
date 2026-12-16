<script setup lang="ts">
import { Link } from '@inertiajs/vue3';
import AppLogo from '@/components/ui/AppLogo.vue';
import MobileMenu from '@/components/navigation/MobileMenu.vue';
</script>

<template>
  <div
    class="flex shrink-0 items-center justify-between border-b border-light-highlight-med bg-light-surface px-4 py-3 md:hidden dark:border-dark-highlight-med dark:bg-dark-surface"
  >
    <Link href="/" class="flex items-center gap-2 rounded-md text-xl font-black">
      <AppLogo class="size-7" />
      Rincuma
    </Link>
    <MobileMenu />
  </div>
</template>
