<script setup lang="ts">
import { router } from '@inertiajs/vue3';
import { computed, ref } from 'vue';
import AppSwitch from '@/components/ui/AppSwitch.vue';
import type { NotificationSettings } from '@/types/notification';

/** Turns reminders on and off on its own, like completing a task. */
const props = defineProps<{ settings: NotificationSettings | null }>();
const toggling = ref(false);
const toggleError = ref('');
const enabled = computed(() => props.settings?.enabled ?? false);
const help = computed(() => {
  if (!props.settings) {
    return 'Save a topic URL first.';
  }

  return enabled.value
    ? 'Send a notification when a task is due. Tasks due in the same minute share one.'
    : 'Reminders are paused. You can still configure your connection.';
});

function toggle(value: boolean) {
  toggleError.value = '';
  router.visit('/settings/notifications/enabled', {
    method: value ? 'post' : 'delete',
    preserveScroll: true,
    preserveState: true,
    onStart: () => {
      toggling.value = true;
    },
    onError: (errors) => {
      toggleError.value = errors.enabled ?? 'Could not change task reminders. Please try again.';
    },
    onFinish: () => {
      toggling.value = false;
    },
  });
}
</script>

<template>
  <div class="flex items-center justify-between gap-6">
    <div>
      <label for="notification-enabled" class="cursor-pointer font-serif font-bold">Task reminders</label>
      <p id="notification-enabled-help" class="mt-1 text-xs leading-relaxed text-light-subtle dark:text-dark-subtle">
        {{ help }}
      </p>
      <p v-if="toggleError" role="alert" class="mt-1 text-xs text-light-love dark:text-dark-love">
        {{ toggleError }}
      </p>
    </div>
    <AppSwitch
      id="notification-enabled"
      :model-value="enabled"
      :disabled="!settings || toggling"
      aria-describedby="notification-enabled-help"
      class="disabled:cursor-not-allowed disabled:opacity-50"
      @update:model-value="toggle"
    />
  </div>
</template>
