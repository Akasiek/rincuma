<script setup lang="ts">
defineProps<{
  label: string;
  items: { to: string; icon: string; label: string; count?: number }[];
}>();
const emit = defineEmits<{ navigate: [] }>();
</script>

<template>
  <nav :aria-label="label" class="space-y-1 font-serif text-sm">
    <NuxtLink
      v-for="{ to, label: itemLabel, icon, count } in items"
      :key="to"
      :to="to"
      class="flex items-center gap-2.5 rounded-md px-3 py-2.5 hover:bg-light-highlight-med dark:hover:bg-dark-highlight-med"
      exact-active-class="bg-light-highlight-med/50 dark:bg-dark-highlight-med/50"
      @click="emit('navigate')"
    >
      <Icon :name="icon" class="size-4 shrink-0" aria-hidden="true" />
      <span class="flex-1">{{ itemLabel }}</span>
      <NavigationCount :count="count" />
    </NuxtLink>
  </nav>
</template>
