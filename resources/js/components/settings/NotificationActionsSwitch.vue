<script setup lang="ts">
import { router } from '@inertiajs/vue3';
import { computed, ref } from 'vue';
import AppSwitch from '@/components/ui/AppSwitch.vue';
import type { NotificationSettings } from '@/types/notification';

/** Turns the reminders' actions on and off on its own, like task reminders. */
const props = defineProps<{ settings: NotificationSettings | null }>();
const toggling = ref(false);
const toggleError = ref('');
const enabled = computed(() => props.settings?.actions_enabled ?? true);

function toggle(value: boolean) {
  const failed = () => {
    toggleError.value = 'Could not change notification actions. Please try again.';
    return false;
  };
  toggleError.value = '';
  router.visit('/settings/notifications/actions', {
    method: value ? 'post' : 'delete',
    preserveScroll: true,
    preserveState: true,
    onStart: () => {
      toggling.value = true;
    },
    onError: (errors) => {
      toggleError.value = errors.actions ?? 'Could not change notification actions. Please try again.';
    },
    onHttpException: failed,
    onNetworkError: failed,
    onFinish: () => {
      toggling.value = false;
    },
  });
}
</script>

<template>
  <div class="flex items-center justify-between gap-6">
    <div>
      <label for="notification-actions" class="cursor-pointer font-serif font-bold">Notification actions</label>
      <p id="notification-actions-help" class="mt-1 text-xs leading-relaxed text-light-subtle dark:text-dark-subtle">
        Add actions that open or complete the task to each reminder.
      </p>
      <p v-if="toggleError" role="alert" class="mt-1 text-xs text-light-love dark:text-dark-love">
        {{ toggleError }}
      </p>
    </div>
    <AppSwitch
      id="notification-actions"
      :model-value="enabled"
      :disabled="!settings || toggling"
      aria-describedby="notification-actions-help"
      class="disabled:cursor-not-allowed disabled:opacity-50"
      @update:model-value="toggle"
    />
  </div>
</template>
