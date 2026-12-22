<script setup lang="ts">
import AppButton from '@/components/ui/AppButton.vue';

/** `disabled` locks the section while the other profile form saves. */
defineProps<{ title: string; description: string; processing: boolean; dirty: boolean; disabled?: boolean }>();
const emit = defineEmits<{ discard: [] }>();
</script>

<template>
  <!-- Inert rather than disabled while saving: disabled inputs drop out of the form data the save reads back. -->
  <fieldset
    :disabled="disabled"
    :inert="processing"
    :class="{ '[&_input]:opacity-50': processing }"
    class="min-w-0 rounded-lg border border-light-highlight-med bg-light-surface p-5 sm:p-6 dark:border-dark-highlight-med dark:bg-dark-surface"
  >
    <legend class="sr-only">{{ title }}</legend>
    <h2 class="text-xl font-bold">{{ title }}</h2>
    <p class="mt-2 font-sans text-sm leading-relaxed text-light-subtle dark:text-dark-subtle">{{ description }}</p>
    <div class="mt-6 space-y-5"><slot /></div>
    <div class="mt-6 flex flex-wrap gap-3">
      <AppButton type="submit" variant="primary" size="sm" :loading="processing" :disabled="disabled || !dirty">
        {{ processing ? 'Saving…' : 'Save changes' }}
      </AppButton>
      <AppButton size="sm" :disabled="disabled || processing || !dirty" @click="emit('discard')">
        Discard changes
      </AppButton>
    </div>
  </fieldset>
</template>
