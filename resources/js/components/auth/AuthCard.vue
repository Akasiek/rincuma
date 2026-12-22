<template>
  <section
    class="auth-card w-full rounded-2xl border border-light-highlight-med/70 bg-light-surface p-7 sm:p-10 dark:border-dark-highlight-med dark:bg-dark-surface"
  >
    <slot />
  </section>
</template>

<style scoped>
.auth-card {
  box-shadow: 0 24px 70px -32px color-mix(in srgb, var(--color-light-text) 25%, transparent);
}

.auth-card :deep(input) {
  min-height: 3rem;
  border-width: 1px;
  border-radius: 0.5rem;
  transition:
    border-color 150ms,
    box-shadow 150ms;
}

.auth-card :deep(input:focus-visible) {
  outline-color: var(--color-light-pine);
  outline-offset: 3px;
}

.auth-card :deep(button[type='submit']) {
  min-height: 3rem;
  border-radius: 0.5rem;
}

.dark .auth-card {
  box-shadow: 0 24px 70px -32px rgb(0 0 0 / 45%);
}

.dark .auth-card :deep(input:focus-visible) {
  outline-color: var(--color-dark-foam);
}
</style>
