<script setup lang="ts">
const props = defineProps<{
  name: string;
  label: string;
  as?: 'input' | 'textarea';
  optional?: boolean;
  error?: string;
  type?: string;
  autocomplete?: string;
  placeholder?: string;
  defaultValue?: string;
}>();

// Optional: forms that read the DOM, like Inertia's `<Form>`, pass `defaultValue` instead.
const model = defineModel<string | null>();
const id = `field-${props.name}`;
</script>

<template>
  <div>
    <label :for="id" class="mb-2 block font-serif text-sm font-medium">
      {{ label }}
      <span v-if="optional" class="font-normal text-light-subtle dark:text-dark-subtle">(optional)</span>
    </label>
    <component
      :is="as ?? 'input'"
      :id="id"
      :name="name"
      :type="as === 'textarea' ? undefined : (type ?? 'text')"
      :autocomplete="autocomplete"
      :placeholder="placeholder"
      :value="model ?? defaultValue"
      @input="model = ($event.target as HTMLInputElement).value"
      :aria-invalid="error ? true : undefined"
      :aria-describedby="error ? `${id}-error` : undefined"
      :class="{ 'min-h-26 resize-y': as === 'textarea' }"
      class="w-full rounded-md border-2 border-light-highlight-med bg-light-base px-3 py-2.5 font-sans text-sm placeholder:text-light-muted disabled:cursor-not-allowed disabled:opacity-50 aria-invalid:border-light-love dark:border-dark-highlight-med dark:bg-dark-base dark:placeholder:text-dark-muted dark:aria-invalid:border-dark-love"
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
