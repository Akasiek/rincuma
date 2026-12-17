<script setup lang="ts">
import { Link, usePage } from '@inertiajs/vue3';
import { computed } from 'vue';
import AppLogo from '@/components/ui/AppLogo.vue';
import AppScrollArea from '@/components/ui/AppScrollArea.vue';
import NavigationLinks from '@/components/navigation/NavigationLinks.vue';
import ProfileMenu from '@/components/navigation/ProfileMenu.vue';
import NavigationSection from '@/components/navigation/NavigationSection.vue';
import { arrangeBuiltInViews } from '@/lib/views';
import IconSettings from '~icons/carbon/settings';

const emit = defineEmits<{ navigate: [] }>();
const page = usePage();
const views = computed(() => {
  const sidebar = page.props.sidebar;
  const arranged = arrangeBuiltInViews(sidebar?.built_in_view_order ?? null, sidebar?.hidden_built_in_views ?? null);

  return arranged.filter((view) => !view.hidden).map((view) => ({ ...view, count: sidebar?.counts[view.value] }));
});
const personalItems = [{ href: '/settings', icon: IconSettings, label: 'Settings' }];
</script>

<template>
  <div class="flex h-full min-h-0 flex-col">
    <div class="flex shrink-0 items-center justify-between gap-3 px-3 py-5">
      <Link href="/" class="flex min-w-0 flex-1 items-center gap-1 rounded-md px-1" @click="emit('navigate')">
        <AppLogo class="size-8" />
        <span class="text-2xl font-black">Rincuma</span>
      </Link>
      <slot name="actions" />
    </div>

    <AppScrollArea class="min-h-0 flex-1" label="Navigation">
      <div class="space-y-5 px-3 pb-4">
        <NavigationLinks label="Task navigation" :items="views" @navigate="emit('navigate')" />
        <div class="space-y-1">
          <NavigationSection section="projects" @navigate="emit('navigate')" />
          <NavigationSection section="tags" @navigate="emit('navigate')" />
        </div>
      </div>
    </AppScrollArea>

    <div
      class="shrink-0 border-t border-light-highlight-med px-3 pt-4 pb-[calc(1rem+env(safe-area-inset-bottom))] dark:border-dark-highlight-med"
    >
      <NavigationLinks label="Personal navigation" :items="personalItems" @navigate="emit('navigate')" />
      <ProfileMenu class="mt-1" />
    </div>
  </div>
</template>
