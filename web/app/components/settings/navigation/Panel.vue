<script setup lang="ts">
import { useToastManager } from "reka-ui";
import type { SelectModelValue, SelectOption } from "#shared/types/select";

const preferences = useNavigationPreferencesStore();
const dictionaries = useDictionariesStore();
const toast = useToastManager();

const defaultView = computed(() =>
  resolveDefaultView(
    preferences.preferences.default_view,
    dictionaries.projects,
    dictionaries.tags,
  ),
);
const options = computed<SelectOption[]>(() => [
  ...builtInViews.map(({ value, label }) => ({ value, label, group: "Built-in views" })),
  ...sortByName(dictionaries.projects.filter((project) => !project.archived_at)).map((project) => ({
    value: `project:${project.id}`,
    label: project.name,
    group: "Projects",
  })),
  ...sortByName(dictionaries.tags).map((tag) => ({
    value: `tag:${tag.id}`,
    label: tag.name,
    group: "Tags",
  })),
]);

function sortByName<T extends { name: string }>(records: T[]): T[] {
  return [...records].sort((left, right) => left.name.localeCompare(right.name));
}

async function saveDefaultView(value: SelectModelValue) {
  try {
    await preferences.setDefaultView(String(value));
  } catch {
    toast.add({
      title: "Could not save the default view",
      description: "Please try again.",
      status: "error",
    });
  }
}
</script>

<template>
  <section aria-labelledby="navigation-settings-title">
    <div class="mb-6">
      <h2 id="navigation-settings-title" class="text-xl font-bold">Navigation</h2>
      <p
        class="mt-2 max-w-xl font-sans text-sm leading-relaxed text-light-subtle dark:text-dark-subtle"
      >
        Choose the view Rincuma opens when you start the app.
      </p>
    </div>

    <div class="max-w-sm">
      <AppSelect
        id="default-view"
        label="Default view"
        :model-value="defaultView"
        :options="options"
        :disabled="preferences.saving.defaultView"
        @update:model-value="saveDefaultView"
      />
    </div>
  </section>
</template>
