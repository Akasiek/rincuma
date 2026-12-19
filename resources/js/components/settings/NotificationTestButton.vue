<script setup lang="ts">
import { router } from '@inertiajs/vue3';
import { ref } from 'vue';
import AppButton from '@/components/ui/AppButton.vue';

/** Sends a test message through the saved connection, so unsaved edits are not tested. */
defineProps<{ disabled: boolean }>();
const sending = ref(false);
const testError = ref('');

function send() {
  testError.value = '';
  router.post(
    '/settings/notifications/test',
    {},
    {
      preserveScroll: true,
      preserveState: true,
      onStart: () => {
        sending.value = true;
      },
      onError: (errors) => {
        testError.value = errors.test ?? 'Could not send the test notification. Please try again.';
      },
      onFinish: () => {
        sending.value = false;
      },
    },
  );
}
</script>

<template>
  <AppButton size="sm" :loading="sending" :disabled="disabled || sending" @click="send">
    Send test notification
  </AppButton>
  <p v-if="testError" role="alert" class="basis-full text-xs text-light-love dark:text-dark-love">
    {{ testError }}
  </p>
</template>
