<script setup lang="ts">
import { useForm } from '@inertiajs/vue3';
import { computed } from 'vue';
import NotificationAuthorizationField from '@/components/settings/NotificationAuthorizationField.vue';
import NotificationActionsSwitch from '@/components/settings/NotificationActionsSwitch.vue';
import NotificationDailyReminder from '@/components/settings/NotificationDailyReminder.vue';
import NotificationProviderField from '@/components/settings/NotificationProviderField.vue';
import NotificationReminderSwitch from '@/components/settings/NotificationReminderSwitch.vue';
import NotificationTestButton from '@/components/settings/NotificationTestButton.vue';
import NotificationTopicField from '@/components/settings/NotificationTopicField.vue';
import AppButton from '@/components/ui/AppButton.vue';
import UnsavedChangesDialog from '@/components/ui/UnsavedChangesDialog.vue';
import { useUnsavedChangesGuard } from '@/composables/useUnsavedChangesGuard';
import type { NotificationSettings } from '@/types/notification';
import IconCircleDash from '~icons/carbon/circle-dash';

/** The ntfy connection form. The reminder settings above it save on their own. */
const props = defineProps<{ settings: NotificationSettings | null }>();
const connection = useForm({
  provider: 'ntfy',
  url: '',
  /** Blank keeps the saved secret. */
  authorization: '',
  remove_authorization: false,
});
const canSave = computed(() => connection.isDirty || !props.settings);
const canTest = computed(() => !!props.settings && !connection.isDirty && !connection.processing);
const guarded = computed(() => connection);
const guard = useUnsavedChangesGuard([guarded], '/settings/notifications');

fill();

function fill() {
  connection.defaults({
    provider: props.settings?.provider ?? 'ntfy',
    url: props.settings?.url ?? '',
    authorization: '',
    remove_authorization: false,
  });
  connection.reset();
  connection.clearErrors();
}

function submit() {
  connection.put('/settings/notifications', {
    preserveScroll: true,
    preserveState: true,
    onSuccess: fill,
    onFinish: () => guard.resume(),
  });
}
</script>

<template>
  <section aria-labelledby="notification-settings-title">
    <div class="mb-6">
      <h2 id="notification-settings-title" class="text-xl font-bold">Notifications</h2>
      <p class="mt-2 max-w-xl font-sans text-sm leading-relaxed text-light-subtle dark:text-dark-subtle">
        Get a reminder when a task is due. Connect your own notification service to choose where it arrives.
      </p>
    </div>

    <div class="max-w-2xl font-sans">
      <div
        class="rounded-lg border border-light-highlight-med bg-light-surface dark:border-dark-highlight-med dark:bg-dark-surface"
      >
        <NotificationReminderSwitch
          :settings="settings"
          class="border-b border-light-highlight-med p-5 sm:p-6 dark:border-dark-highlight-med"
        />
        <NotificationDailyReminder
          :settings="settings"
          class="border-b border-light-highlight-med p-5 sm:p-6 dark:border-dark-highlight-med"
        />
        <NotificationActionsSwitch
          :settings="settings"
          class="border-b border-light-highlight-med p-5 sm:p-6 dark:border-dark-highlight-med"
        />

        <form
          id="notification-connection"
          class="space-y-6 p-5 sm:p-6"
          novalidate
          :aria-busy="connection.processing"
          @submit.prevent="submit"
        >
          <NotificationProviderField v-model="connection.provider" :error="connection.errors.provider" />
          <NotificationTopicField v-model="connection.url" :error="connection.errors.url" />
          <NotificationAuthorizationField
            v-model="connection.authorization"
            v-model:removing="connection.remove_authorization"
            :saved="settings?.has_authorization ?? false"
            :error="connection.errors.authorization"
          />
        </form>
      </div>

      <div class="mt-6 flex flex-wrap items-center gap-3">
        <AppButton
          type="submit"
          form="notification-connection"
          variant="primary"
          size="sm"
          :loading="connection.processing"
          :disabled="!canSave"
        >
          <IconCircleDash
            v-if="connection.processing"
            class="size-4 animate-spin motion-reduce:animate-none"
            aria-hidden="true"
          />
          {{ connection.processing ? 'Saving…' : 'Save changes' }}
        </AppButton>
        <AppButton size="sm" :disabled="connection.processing || !connection.isDirty" @click="fill">
          Discard changes
        </AppButton>
        <NotificationTestButton :disabled="!canTest" />
      </div>
    </div>
  </section>

  <UnsavedChangesDialog
    :open="guard.confirming.value"
    :saving="guard.saving.value"
    @stay="guard.stay"
    @leave="guard.leave"
  />
</template>
