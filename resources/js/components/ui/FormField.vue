<script setup lang="ts">
const props = defineProps<{
  name: string;
  label: string;
  error?: string;
  type?: string;
  autocomplete?: string;
  placeholder?: string;
  defaultValue?: string;
}>();

// Optional: forms that read the DOM, like Inertia's `<Form>`, pass `defaultValue` instead.
const model = defineModel<string>();
const id = `field-${props.name}`;
</script>

<template>
  <div>
    <label :for="id" class="mb-2 block font-serif text-sm font-medium">{{ label }}</label>
    <input
      :id="id"
      :name="name"
      :type="type ?? 'text'"
      :autocomplete="autocomplete"
      :placeholder="placeholder"
      :value="model ?? defaultValue"
      @input="model = ($event.target as HTMLInputElement).value"
      :aria-invalid="error ? true : undefined"
      :aria-describedby="error ? `${id}-error` : undefined"
      class="w-full rounded-md border-2 border-light-highlight-med bg-light-base px-3 py-2.5 font-sans text-sm placeholder:text-light-muted aria-invalid:border-light-love dark:border-dark-highlight-med dark:bg-dark-base dark:placeholder:text-dark-muted dark:aria-invalid:border-dark-love"
    />
    <p
      v-if="error"
      :id="`${id}-error`"
      aria-live="polite"
      class="mt-1 font-sans text-xs text-light-love dark:text-dark-love"
    >
      {{ error }}
    </p>
  </div>
</template>
