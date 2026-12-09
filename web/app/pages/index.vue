<script setup lang="ts">
definePageMeta({
  middleware: () => {
    const { preferences } = useNavigationPreferencesStore();
    const { projects, tags } = useDictionariesStore();
    const view = resolveDefaultView(preferences.default_view, projects, tags);

    return navigateTo(getViewPath(view), { replace: true });
  },
});
</script>

<template>
  <div />
</template>
