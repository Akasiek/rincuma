<script setup lang="ts">
import { router } from '@inertiajs/vue3';
import { useMediaQuery } from '@vueuse/core';
import {
  DialogClose,
  DialogContent,
  DialogOverlay,
  DialogPortal,
  DialogRoot,
  DialogTitle,
  DialogTrigger,
} from 'reka-ui';
import { onBeforeUnmount, ref, watch } from 'vue';
import AppButton from '@/components/ui/AppButton.vue';
import NavigationContent from '@/components/navigation/NavigationContent.vue';
import IconClose from '~icons/carbon/close';
import IconMenu from '~icons/carbon/menu';

const open = ref(false);
const desktop = useMediaQuery('(min-width: 768px)');
const close = () => {
  open.value = false;
};

onBeforeUnmount(router.on('navigate', close));
watch(desktop, (isDesktop) => isDesktop && close());
</script>

<template>
  <DialogRoot v-model:open="open">
    <DialogTrigger as-child>
      <AppButton size="sm">
        <IconMenu class="size-4" aria-hidden="true" />
        Menu
      </AppButton>
    </DialogTrigger>
    <DialogPortal>
      <DialogOverlay class="mobile-menu-overlay fixed inset-0 z-50 bg-black/40" />
      <DialogContent
        :aria-describedby="undefined"
        class="mobile-menu-content fixed inset-y-0 left-0 z-50 h-dvh w-[min(20rem,calc(100%-3rem))] overflow-hidden bg-light-surface pl-[env(safe-area-inset-left)] font-serif text-light-text dark:bg-dark-surface dark:text-dark-text"
      >
        <DialogTitle class="sr-only">Navigation</DialogTitle>
        <NavigationContent @navigate="close">
          <template #actions>
            <DialogClose
              aria-label="Close menu"
              class="flex size-10 cursor-pointer items-center justify-center rounded-md hover:bg-light-highlight-med dark:hover:bg-dark-highlight-med"
            >
              <IconClose class="size-5" aria-hidden="true" />
            </DialogClose>
          </template>
        </NavigationContent>
      </DialogContent>
    </DialogPortal>
  </DialogRoot>
</template>

<style scoped>
.mobile-menu-overlay[data-state='open'] {
  animation: overlay-in 220ms var(--ease-drawer);
}

.mobile-menu-overlay[data-state='closed'] {
  animation: overlay-out 180ms var(--ease-drawer) forwards;
}

.mobile-menu-content[data-state='open'] {
  animation: content-in 220ms var(--ease-drawer);
}

.mobile-menu-content[data-state='closed'] {
  animation: content-out 180ms var(--ease-drawer) forwards;
}

@keyframes overlay-in {
  from {
    opacity: 0;
  }
}

@keyframes overlay-out {
  to {
    opacity: 0;
  }
}

@keyframes content-in {
  from {
    transform: translateX(-100%);
  }
}

@keyframes content-out {
  to {
    transform: translateX(-100%);
  }
}

@media (prefers-reduced-motion: reduce) {
  .mobile-menu-content[data-state='open'] {
    animation-name: motion-fade-in;
  }

  .mobile-menu-content[data-state='closed'] {
    animation-name: motion-fade-out;
  }
}
</style>
