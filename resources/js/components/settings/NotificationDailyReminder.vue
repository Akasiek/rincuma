<script setup lang="ts">
import { router } from '@inertiajs/vue3';
import { Time, parseTime } from '@internationalized/date';
import type { TimeValue } from 'reka-ui';
import { computed, ref, shallowRef, watch } from 'vue';
import AppSwitch from '@/components/ui/AppSwitch.vue';
import TimeInput from '@/components/ui/TimeInput.vue';
import type { NotificationSettings } from '@/types/notification';

/** The Daily reminder's switch and time. Both save on their own, along with the browser's time zone. */
const props = defineProps<{ settings: NotificationSettings | null }>();
const path = '/settings/notifications/daily-reminder';
const toggling = ref(false);
const saveError = ref('');
const enabled = computed(() => props.settings?.daily_reminder.enabled ?? false);
const savedTime = computed(() => props.settings?.daily_reminder.time ?? '12:00');
/** Without task reminders the daily one is paused. */
const paused = computed(() => !props.settings?.enabled);
const time = shallowRef<TimeValue | undefined>(parseTime(savedTime.value));

watch(savedTime, restoreTime);

function restoreTime() {
  time.value = parseTime(savedTime.value);
}

/** Like `07:45`, as the server sends it. */
function enteredTime() {
  return time.value && new Time(time.value.hour, time.value.minute).toString().slice(0, 5);
}

function toggle(value: boolean) {
  toggling.value = true;
  save(value, () => {
    toggling.value = false;
  });
}

function saveTime() {
  const entered = enteredTime();
  if (!entered) {
    restoreTime();
    return;
  }

  if (entered !== savedTime.value) {
    save(true);
  }
}

/** Saves once focus leaves the whole field, not on the way from the hour to the minute. */
function saveTimeOnLeave(event: FocusEvent) {
  const field = event.currentTarget as HTMLElement;
  if (!field.contains(event.relatedTarget as Node | null)) {
    saveTime();
  }
}

function save(on: boolean, onFinish?: () => void) {
  const failed = () => {
    saveError.value = 'Could not save the daily reminder. Please try again.';
    return false;
  };
  saveError.value = '';
  router.visit(path, {
    method: on ? 'put' : 'delete',
    data: on ? { time: enteredTime() ?? savedTime.value } : {},
    preserveScroll: true,
    preserveState: true,
    onError: (errors) => {
      saveError.value = errors.time ?? 'Could not save the daily reminder. Please try again.';
    },
    onHttpException: failed,
    onNetworkError: failed,
    onFinish,
  });
}
</script>

<template>
  <div>
    <div class="flex items-center justify-between gap-6">
      <div>
        <label for="daily-reminder-enabled" class="cursor-pointer font-serif font-bold">Daily reminder</label>
        <p id="daily-reminder-help" class="mt-1 text-xs leading-relaxed text-light-subtle dark:text-dark-subtle">
          Send a notification for each task due today without a time.
        </p>
      </div>
      <AppSwitch
        id="daily-reminder-enabled"
        :model-value="enabled"
        :disabled="paused || toggling"
        aria-describedby="daily-reminder-help"
        class="disabled:cursor-not-allowed disabled:opacity-50"
        @update:model-value="toggle"
      />
    </div>

    <div v-if="enabled" class="mt-4 flex flex-wrap items-center gap-x-3 gap-y-2">
      <TimeInput
        v-model="time"
        label="Daily reminder time"
        describedby="daily-reminder-zone"
        :invalid="!!saveError"
        class="text-sm"
        @focusout="saveTimeOnLeave"
        @keydown.enter="saveTime"
      />
      <p id="daily-reminder-zone" class="text-xs wrap-anywhere text-light-subtle dark:text-dark-subtle">
        {{ settings?.daily_reminder.time_zone }}
      </p>
    </div>
    <p v-if="saveError" role="alert" class="mt-2 text-xs text-light-love dark:text-dark-love">{{ saveError }}</p>
  </div>
</template>
