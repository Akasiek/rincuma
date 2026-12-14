<script setup lang="ts">
import { router } from '@inertiajs/vue3';
import { ToastDescription, ToastProvider, ToastRoot, ToastViewport } from 'reka-ui';
import { onBeforeUnmount, ref } from 'vue';

type Toast = { id: number; text: string };

const toasts = ref<Toast[]>([]);
let nextId = 0;

const stopListening = router.on('flash', (event) => {
  const text = event.detail.flash.toast;
  if (text) {
    toasts.value.push({ id: nextId++, text });
  }
});

onBeforeUnmount(stopListening);

function dismiss(id: number) {
  toasts.value = toasts.value.filter((toast) => toast.id !== id);
}
</script>

<template>
  <ToastProvider>
    <ToastRoot
      v-for="toast in toasts"
      :key="toast.id"
      class="border bg-white px-4 py-2 text-sm shadow"
      @update:open="(open) => open || dismiss(toast.id)"
    >
      <ToastDescription>{{ toast.text }}</ToastDescription>
    </ToastRoot>
    <ToastViewport class="fixed right-4 bottom-4 z-50 grid w-72 gap-2" />
  </ToastProvider>
</template>
