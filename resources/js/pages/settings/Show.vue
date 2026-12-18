<script setup lang="ts">
import { router } from '@inertiajs/vue3';
import { TabsContent, TabsList, TabsRoot, TabsTrigger } from 'reka-ui';
import DictionaryPanel from '@/components/dictionary/DictionaryPanel.vue';
import BuiltInViewList from '@/components/settings/BuiltInViewList.vue';
import DefaultViewSelect from '@/components/settings/DefaultViewSelect.vue';
import NotificationSettingsPanel from '@/components/settings/NotificationSettingsPanel.vue';
import PageHeading from '@/components/layout/PageHeading.vue';
import type { Project, Tag } from '@/types/dictionary';
import type { NotificationSettings } from '@/types/notification';
import IconFolder from '~icons/carbon/folder';
import IconMenu from '~icons/carbon/menu';
import IconNotification from '~icons/carbon/notification';
import IconTag from '~icons/carbon/tag';

/** Each tab has its own address, so a save's redirect back keeps it open. */
defineProps<{
  tab: string;
  projects?: Project[];
  tags?: Tag[];
  notifications?: NotificationSettings | null;
}>();
const tabs = [
  { value: 'navigation', href: '/settings', label: 'Navigation', icon: IconMenu },
  { value: 'projects', href: '/settings/projects', label: 'Projects', icon: IconFolder },
  { value: 'tags', href: '/settings/tags', label: 'Tags', icon: IconTag },
  { value: 'notifications', href: '/settings/notifications', label: 'Notifications', icon: IconNotification },
];

function open(value: unknown) {
  const tab = tabs.find((item) => item.value === value);

  if (tab) {
    router.visit(tab.href, { preserveScroll: true });
  }
}
</script>

<template>
  <PageHeading title="Settings" />

  <TabsRoot :model-value="tab" @update:model-value="open">
    <TabsList
      aria-label="Settings categories"
      class="mb-8 flex flex-wrap gap-x-6 gap-y-3 border-b border-light-highlight-med dark:border-dark-highlight-med"
    >
      <TabsTrigger
        v-for="tab in tabs"
        :key="tab.value"
        :value="tab.value"
        class="-mb-px flex cursor-pointer items-center gap-2 border-b-2 border-transparent px-1 pb-3 font-sans text-sm text-light-subtle transition-colors data-[state=active]:border-light-pine data-[state=active]:text-light-pine dark:text-dark-subtle dark:data-[state=active]:border-dark-foam dark:data-[state=active]:text-dark-foam"
      >
        <component :is="tab.icon" class="size-4" aria-hidden="true" />
        {{ tab.label }}
      </TabsTrigger>
    </TabsList>

    <TabsContent value="navigation">
      <section aria-labelledby="navigation-settings-title">
        <div class="mb-8">
          <h2 id="navigation-settings-title" class="text-xl font-bold">Navigation</h2>
          <p class="mt-2 max-w-xl font-sans text-sm leading-relaxed text-light-subtle dark:text-dark-subtle">
            Decide where Rincuma starts and which views the navigation shows.
          </p>
        </div>

        <div class="max-w-xl divide-y divide-light-highlight-med dark:divide-dark-highlight-med">
          <DefaultViewSelect class="pb-8" />
          <BuiltInViewList class="pt-8" />
        </div>
      </section>
    </TabsContent>

    <TabsContent value="projects">
      <DictionaryPanel kind="project" :records="projects ?? []" />
    </TabsContent>

    <TabsContent value="tags">
      <DictionaryPanel kind="tag" :records="tags ?? []" />
    </TabsContent>

    <TabsContent value="notifications">
      <NotificationSettingsPanel :settings="notifications ?? null" />
    </TabsContent>
  </TabsRoot>
</template>
