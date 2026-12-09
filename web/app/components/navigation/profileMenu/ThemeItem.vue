<script setup lang="ts">
import { DropdownMenuItem } from "reka-ui";

defineProps<{ disabled: boolean }>();

const isDark = useDark();
const toggleDark = useToggle(isDark);
</script>

<template>
  <!-- Keeps the menu open so the theme change is visible right away. -->
  <DropdownMenuItem
    :disabled="disabled"
    class="flex cursor-pointer items-center gap-2.5 rounded-md px-3 py-2.5 outline-none data-disabled:pointer-events-none data-disabled:opacity-50 data-highlighted:bg-light-highlight-med dark:data-highlighted:bg-dark-highlight-med"
    @select.prevent="toggleDark()"
  >
    <Icon
      :name="isDark ? 'carbon:sun' : 'carbon:moon'"
      class="size-4 shrink-0"
      aria-hidden="true"
    />
    {{ isDark ? "Light mode" : "Dark mode" }}
  </DropdownMenuItem>
</template>
