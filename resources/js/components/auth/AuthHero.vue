<script setup lang="ts">
import AppLogo from '@/components/ui/AppLogo.vue';
</script>

<template>
  <section aria-label="Rincuma" class="min-w-0">
    <div class="flex items-center gap-3">
      <AppLogo class="size-10" />
      <span class="text-3xl font-bold tracking-tight">Rincuma</span>
    </div>

    <div class="mt-8 hidden lg:block">
      <p class="max-w-md text-[3.75rem] leading-[1.08] font-semibold tracking-[-0.045em]">
        Give your plans
        <br />
        <em class="font-medium text-light-pine dark:text-dark-foam">a place.</em>
      </p>
      <p class="mt-5 max-w-md font-sans text-sm leading-7 text-light-subtle dark:text-dark-subtle">
        Keep track of what needs doing, all in one place.
      </p>
    </div>
  </section>
</template>
