<script setup lang="ts">
import { usePage } from '@inertiajs/vue3';
import { computed } from 'vue';
import { useSaveNavigation } from '@/composables/useSaveNavigation';
import { builtInViews } from '@/lib/views';
import AppSelect from '@/components/ui/AppSelect.vue';

const page = usePage();
const save = useSaveNavigation();
// #16 adds projects and tags, which fall back to Inbox until then.
const defaultView = computed(() => {
  const saved = page.props.navigation?.default_view;
  return builtInViews.find((view) => view.value === saved)?.value ?? builtInViews[0]!.value;
});

function saveDefaultView(view: string) {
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
      <AppSelect
        id="default-view"
        :model-value="defaultView"
        :options="builtInViews"
        @update:model-value="saveDefaultView"
      />
    </div>
  </section>
</template>
