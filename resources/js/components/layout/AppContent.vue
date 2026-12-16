<script setup lang="ts">
import AppScrollArea from '@/components/ui/AppScrollArea.vue';
</script>

<template>
  <main class="min-h-0 min-w-0 flex-1 overflow-hidden">
    <AppScrollArea class="h-full">
      <div class="px-4 py-8 pb-28 sm:px-8 lg:px-12 lg:py-12 lg:pb-28">
        <div class="mx-auto max-w-4xl">
          <slot />
        </div>
      </div>
    </AppScrollArea>
  </main>
</template>
