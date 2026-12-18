<script setup lang="ts">
import AppSelect from '@/components/ui/AppSelect.vue';

defineProps<{ error?: string }>();
const provider = defineModel<string>({ required: true });
const providers = [{ value: 'ntfy', label: 'ntfy' }];
</script>

<template>
  <div>
    <label for="field-provider" class="mb-2 block font-serif text-sm font-medium">Provider</label>
    <AppSelect id="field-provider" v-model="provider" :options="providers" />
    <p v-if="error" class="mt-1 text-xs text-light-love dark:text-dark-love">
      {{ error }}
    </p>
  </div>
</template>
