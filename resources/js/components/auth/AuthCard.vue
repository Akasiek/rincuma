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

.dark .auth-card {
  box-shadow: 0 24px 70px -32px rgb(0 0 0 / 45%);
}
</style>
