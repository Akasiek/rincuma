<script setup lang="ts">
import FormField from '@/components/ui/FormField.vue';

defineProps<{ error?: string }>();
const url = defineModel<string>({ required: true });
// A static attribute holding `//` breaks vue-tsc's generated code, so the URL lives here.
const placeholder = 'https://ntfy.example.com/my-tasks';
</script>

<template>
  <div>
    <FormField
      v-model="url"
      name="url"
      label="Topic URL"
      type="url"
      autocomplete="url"
      :placeholder="placeholder"
      :error="error"
    />
    <p class="mt-2 text-xs leading-relaxed text-light-subtle dark:text-dark-subtle">
      The full address of your ntfy topic, including its name.
    </p>
  </div>
</template>
