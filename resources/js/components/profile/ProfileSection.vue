<script setup lang="ts">
import AppButton from '@/components/ui/AppButton.vue';

defineProps<{ title: string; description: string; processing: boolean; dirty: boolean }>();
const emit = defineEmits<{ discard: [] }>();
</script>

<template>
  <!-- Not disabled while saving: disabled inputs drop out of the form data the save reads back. -->
  <fieldset
    class="min-w-0 rounded-lg border border-light-highlight-med bg-light-surface p-5 sm:p-6 dark:border-dark-highlight-med dark:bg-dark-surface"
  >
    <legend class="sr-only">{{ title }}</legend>
    <h2 class="text-xl font-bold">{{ title }}</h2>
    <p class="mt-2 font-sans text-sm leading-relaxed text-light-subtle dark:text-dark-subtle">{{ description }}</p>
    <div class="mt-6 space-y-5"><slot /></div>
    <div class="mt-6 flex flex-wrap gap-3">
      <AppButton type="submit" variant="primary" size="sm" :loading="processing" :disabled="!dirty">
        {{ processing ? 'Saving…' : 'Save changes' }}
      </AppButton>
      <AppButton size="sm" :disabled="!dirty" @click="emit('discard')">Discard changes</AppButton>
    </div>
  </fieldset>
</template>
