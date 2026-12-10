<script setup lang="ts">
import { ScrollAreaRoot, ScrollAreaScrollbar, ScrollAreaThumb, ScrollAreaViewport } from "reka-ui";

const { label } = defineProps<{ label?: string; viewportClass?: string }>();
const viewport = useTemplateRef<InstanceType<typeof ScrollAreaViewport>>("viewport");

/** Reka always makes the viewport tabbable; an unlabeled area wraps its own focusable content, so drop that extra tab stop. */
onMounted(() => {
  if (!label) {
    viewport.value?.viewportElement?.setAttribute("tabindex", "-1");
  }
});
</script>

<template>
  <ScrollAreaRoot type="auto" class="relative min-h-0 min-w-0 overflow-hidden">
    <ScrollAreaViewport
      ref="viewport"
      :aria-label="label"
      :role="label ? 'region' : undefined"
      :class="viewportClass"
      class="size-full overscroll-contain focus-visible:-outline-offset-2"
    >
      <slot />
    </ScrollAreaViewport>
    <ScrollAreaScrollbar orientation="vertical" class="flex w-2.5 touch-none p-0.5 select-none">
      <ScrollAreaThumb
        class="relative min-h-8 flex-1 rounded-full bg-light-muted/40 hover:bg-light-muted/70 dark:bg-dark-muted/40 dark:hover:bg-dark-muted/70"
      />
    </ScrollAreaScrollbar>
  </ScrollAreaRoot>
</template>
