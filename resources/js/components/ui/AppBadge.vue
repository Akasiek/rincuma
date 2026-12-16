<script setup lang="ts">
const { size = 'md' } = defineProps<{ size?: 'sm' | 'md' }>();

const sizeClasses = {
  sm: 'rounded-sm px-1.5 text-[10px]',
  md: 'rounded-md px-2 text-xs',
};
</script>

<template>
  <span
    :class="sizeClasses[size]"
    class="bg-light-highlight-low py-0.5 font-sans text-light-subtle dark:bg-dark-highlight-low dark:text-dark-subtle"
  >
    <slot />
  </span>
</template>
