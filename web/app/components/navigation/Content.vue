<script setup lang="ts">
const emit = defineEmits<{ navigate: [] }>();
const preferences = useNavigationPreferencesStore();
const activeTaskCounts = useActiveTaskCounts();
const applicationItems = computed(() =>
  preferences.builtInViewItems
    .filter((view) => !view.hidden)
    .map((view) => ({ ...view, count: activeTaskCounts.value[view.value] })),
);
const personalItems = [{ to: "/settings", icon: "carbon:settings", label: "Settings" }];
</script>

<template>
  <div class="flex h-full min-h-0 flex-col">
    <div class="flex shrink-0 items-center justify-between gap-3 px-3 py-5">
      <NuxtLink
        to="/"
        class="flex min-w-0 flex-1 items-center gap-1 rounded-md px-1"
        @click="emit('navigate')"
      >
        <AppLogo class="size-8" />
        <h1 class="text-2xl font-black">Rincuma</h1>
      </NuxtLink>
      <slot name="actions" />
    </div>

    <AppScrollArea class="min-h-0 flex-1" label="Navigation">
      <div class="space-y-5 px-3 pb-4">
        <NavigationSection
          label="Task navigation"
          :items="applicationItems"
          @navigate="emit('navigate')"
        />
        <div class="space-y-2">
          <NavigationDictionarySection section="projects" @navigate="emit('navigate')" />
          <NavigationDictionarySection section="tags" @navigate="emit('navigate')" />
        </div>
      </div>
    </AppScrollArea>

    <div
      class="shrink-0 border-t border-light-highlight-med px-3 pt-4 pb-[calc(1rem+env(safe-area-inset-bottom))] dark:border-dark-highlight-med"
    >
      <NavigationSection
        label="Personal navigation"
        :items="personalItems"
        @navigate="emit('navigate')"
      />
      <NavigationProfileMenu class="mt-1" />
    </div>
  </div>
</template>
