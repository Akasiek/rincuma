<template>
  <section aria-labelledby="navigation-settings-title">
    <div class="mb-8">
      <h2 id="navigation-settings-title" class="text-xl font-bold">Navigation</h2>
      <p
        class="mt-2 max-w-xl font-sans text-sm leading-relaxed text-light-subtle dark:text-dark-subtle"
      >
        Decide where Rincuma starts and which views the navigation shows.
      </p>
    </div>

    <div class="max-w-xl divide-y divide-light-highlight-med dark:divide-dark-highlight-med">
      <SettingsNavigationDefaultViewSelect class="pb-8" />
      <SettingsNavigationBuiltInViewList class="pt-8" />
    </div>
  </section>
</template>
