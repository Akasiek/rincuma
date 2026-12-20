<script setup lang="ts">
import { Link, usePage } from '@inertiajs/vue3';
import type { Component } from 'vue';
import NavigationCount from '@/components/navigation/NavigationCount.vue';
import { isCurrentPath } from '@/lib/navigation';

defineProps<{
  label: string;
  items: { href: string; icon: Component; label: string; count?: number }[];
}>();
const emit = defineEmits<{ navigate: [] }>();
const page = usePage();
</script>

<template>
  <nav :aria-label="label" class="space-y-1 font-serif text-sm">
    <Link
      v-for="item in items"
      :key="item.href"
      :href="item.href"
      :class="{ 'bg-light-highlight-med/50 dark:bg-dark-highlight-med/50': isCurrentPath(page.url, item.href) }"
      :aria-current="isCurrentPath(page.url, item.href) ? 'page' : undefined"
      class="flex items-center gap-2.5 rounded-md px-3 py-2.5 hover:bg-light-highlight-med dark:hover:bg-dark-highlight-med"
      @click="emit('navigate')"
    >
      <component :is="item.icon" class="size-4 shrink-0" aria-hidden="true" />
      <span class="flex-1">{{ item.label }}</span>
      <NavigationCount :count="item.count" />
    </Link>
  </nav>
</template>
