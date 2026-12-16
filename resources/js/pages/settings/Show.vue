<script setup lang="ts">
import { TabsContent, TabsList, TabsRoot, TabsTrigger } from 'reka-ui';
import BuiltInViewList from '@/components/settings/BuiltInViewList.vue';
import DefaultViewSelect from '@/components/settings/DefaultViewSelect.vue';
import PageHeading from '@/components/layout/PageHeading.vue';
import IconMenu from '~icons/carbon/menu';

// #16 adds the Projects and Tags tabs, #20 the Notifications tab.
const tabs = [{ value: 'navigation', label: 'Navigation', icon: IconMenu }];
</script>

<template>
  <PageHeading title="Settings" />

  <TabsRoot :default-value="tabs[0]!.value">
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
  </TabsRoot>
</template>
