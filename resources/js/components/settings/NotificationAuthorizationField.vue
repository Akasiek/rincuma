<script setup lang="ts">
import { computed } from 'vue';

/** The secret is never sent back to the page: blank keeps the saved one, removing clears it on save. */
defineProps<{ saved: boolean; error?: string }>();
const authorization = defineModel<string>({ required: true });
const removing = defineModel<boolean>('removing', { required: true });
const help = computed(() =>
  removing.value
    ? 'Saved authorization will be removed when you save changes.'
    : 'Enter a Bearer token or Basic authorization header. Saved credentials are never displayed.',
);

function toggleRemoval() {
  removing.value = !removing.value;
  authorization.value = '';
}
</script>

<template>
  <div>
    <div class="mb-2 flex items-baseline justify-between gap-4">
      <label for="field-authorization" class="font-serif text-sm font-medium">
        Authorization
        <span class="font-normal text-light-subtle dark:text-dark-subtle">(optional)</span>
      </label>
      <button
        v-if="saved"
        type="button"
        class="cursor-pointer text-xs text-light-love underline-offset-4 hover:underline dark:text-dark-love"
        @click="toggleRemoval"
      >
        {{ removing ? 'Keep saved authorization' : 'Remove saved authorization' }}
      </button>
    </div>
    <input
      id="field-authorization"
      v-model="authorization"
      type="password"
      autocomplete="off"
      spellcheck="false"
      :disabled="removing"
      :placeholder="saved ? 'Leave blank to keep saved authorization' : 'Bearer tk_… or Basic …'"
      :aria-invalid="error ? true : undefined"
      aria-describedby="field-authorization-help"
      class="w-full rounded-md border-2 border-light-highlight-med bg-light-base px-3 py-2.5 text-sm placeholder:text-light-muted disabled:opacity-50 aria-invalid:border-light-love dark:border-dark-highlight-med dark:bg-dark-base dark:placeholder:text-dark-muted dark:aria-invalid:border-dark-love"
    />
    <p id="field-authorization-help" class="mt-2 text-xs leading-relaxed text-light-subtle dark:text-dark-subtle">
      {{ help }}
    </p>
    <p v-if="error" aria-live="polite" class="mt-1 text-xs text-light-love dark:text-dark-love">
      {{ error }}
    </p>
  </div>
</template>
