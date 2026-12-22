<script setup lang="ts">
import { usePage } from '@inertiajs/vue3';
import { computed } from 'vue';
import { useSaveNavigation } from '@/composables/useSaveNavigation';
import { builtInViews } from '@/lib/views';
import ChipSelect, { type ChipValue } from '@/components/ui/ChipSelect.vue';

const page = usePage();
const save = useSaveNavigation();
const options = computed(() => {
  const sidebar = page.props.sidebar;
  const projects = (sidebar?.projects ?? []).map((project) => ({
    value: `project:${project.id}`,
    label: project.name,
    group: 'Projects',
  }));
  const tags = (sidebar?.tags ?? []).map((tag) => ({ value: `tag:${tag.id}`, label: tag.name, group: 'Tags' }));
  const views = builtInViews.map(({ value, label }) => ({ value, label, group: 'Built-in views' }));

  return [...views, ...projects, ...tags];
});
// A deleted or archived project, or a deleted tag, falls back to Inbox like the server does.
const defaultView = computed(() => {
  const saved = page.props.sidebar?.default_view;
  return options.value.find((option) => option.value === saved)?.value ?? builtInViews[0]!.value;
});

function saveDefaultView(value: ChipValue | ChipValue[]) {
  const view = String(value);
  save('default-view', { view }, { default_view: view }, 'Could not save the default view');
}
</script>

<template>
  <section aria-labelledby="default-view-title">
    <h3 id="default-view-title" class="text-lg font-bold">
      <label for="default-view">Default view</label>
    </h3>
    <p class="mt-1 font-sans text-sm text-light-subtle dark:text-dark-subtle">
      Choose the view Rincuma opens when you start the app.
    </p>

    <div class="mt-4 max-w-sm">
      <ChipSelect
        id="default-view"
        label="Default view"
        hide-label
        :model-value="defaultView"
        :options="options"
        @update:model-value="saveDefaultView"
      />
    </div>
  </section>
</template>
