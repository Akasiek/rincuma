<script setup lang="ts">
const props = defineProps<{
  name: string;
  label: string;
  error?: string;
  type?: string;
  autocomplete?: string;
  defaultValue?: string;
}>();

const id = `field-${props.name}`;
</script>

<template>
  <div class="grid gap-1">
    <label :for="id" class="text-sm">{{ label }}</label>
    <input
      :id="id"
      :name="name"
      :type="type ?? 'text'"
      :autocomplete="autocomplete"
      :value="defaultValue"
      :aria-invalid="error ? true : undefined"
      :aria-describedby="error ? `${id}-error` : undefined"
      class="border px-2 py-1"
    />
    <p v-if="error" :id="`${id}-error`" class="text-sm text-red-600">{{ error }}</p>
  </div>
</template>
