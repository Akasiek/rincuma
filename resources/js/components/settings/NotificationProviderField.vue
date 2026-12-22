<script setup lang="ts">
import ChipSelect from '@/components/ui/ChipSelect.vue';

defineProps<{ error?: string }>();
const provider = defineModel<string>({ required: true });
const providers = [{ value: 'ntfy', label: 'ntfy' }];
</script>

<template>
  <div>
    <label for="field-provider" class="mb-2 block font-serif text-sm font-medium">Provider</label>
    <ChipSelect
      id="field-provider"
      label="Provider"
      hide-label
      :model-value="provider"
      :options="providers"
      @update:model-value="provider = String($event)"
    />
    <p v-if="error" class="mt-1 text-xs text-light-love dark:text-dark-love">
      {{ error }}
    </p>
  </div>
</template>
