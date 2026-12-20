<script setup lang="ts">
import { Link, usePage } from '@inertiajs/vue3';
import { CollapsibleContent, CollapsibleRoot, CollapsibleTrigger } from 'reka-ui';
import { computed } from 'vue';
import ColorDot from '@/components/dictionary/ColorDot.vue';
import NavigationCount from '@/components/navigation/NavigationCount.vue';
import { useSaveNavigation } from '@/composables/useSaveNavigation';
import { isCurrentPath } from '@/lib/navigation';
import IconChevronDown from '~icons/carbon/chevron-down';
import IconFolder from '~icons/carbon/folder';
import IconTag from '~icons/carbon/tag';

/** The collapsible Projects or Tags section of the sidebar. */
const props = defineProps<{ section: 'projects' | 'tags' }>();
const emit = defineEmits<{ navigate: [] }>();
const page = usePage();
const save = useSaveNavigation();
const label = computed(() => (props.section === 'projects' ? 'Projects' : 'Tags'));
const icon = computed(() => (props.section === 'projects' ? IconFolder : IconTag));
const items = computed(() => page.props.sidebar?.[props.section] ?? []);
const savedOpen = computed(() => page.props.sidebar?.[`${props.section}_open`]);
const open = computed(() => savedOpen.value ?? items.value.length <= 6);
const active = computed(() => page.url.startsWith(`/${props.section}/`));

function toggle(value: boolean) {
  save(
    'sections',
    { section: props.section, open: value },
    { [`${props.section}_open`]: value },
    'Could not save navigation preferences',
  );
}
</script>

<template>
  <CollapsibleRoot :open="open" @update:open="toggle">
    <CollapsibleTrigger
      :class="{ 'bg-light-highlight-med/50 dark:bg-dark-highlight-med/50': active }"
      class="flex w-full cursor-pointer items-center gap-2.5 rounded-md px-3 py-2.5 text-left font-serif text-sm hover:bg-light-highlight-med dark:hover:bg-dark-highlight-med"
    >
      <component :is="icon" class="size-4 shrink-0" aria-hidden="true" />
      <span class="flex-1">{{ label }}</span>
      <IconChevronDown
        :class="{ '-rotate-90': !open }"
        class="size-4 shrink-0 transition-transform duration-150 ease-(--ease-out-strong) motion-reduce:transition-none"
        aria-hidden="true"
      />
    </CollapsibleTrigger>
    <CollapsibleContent class="section-content overflow-clip [overflow-clip-margin:0.25rem]">
      <nav v-if="items.length" :aria-label="label" class="mt-1 space-y-1 pl-3 font-serif text-sm">
        <Link
          v-for="item in items"
          :key="item.id"
          :href="`/${section}/${item.id}`"
          :title="item.name"
          :class="{
            'bg-light-highlight-med/50 dark:bg-dark-highlight-med/50': isCurrentPath(
              page.url,
              `/${section}/${item.id}`,
            ),
          }"
          :aria-current="isCurrentPath(page.url, `/${section}/${item.id}`) ? 'page' : undefined"
          class="flex min-w-0 items-center gap-2.5 rounded-md px-3 py-2.5 hover:bg-light-highlight-med dark:hover:bg-dark-highlight-med"
          @click="emit('navigate')"
        >
          <ColorDot :color="item.color" class="size-2.5" />
          <span class="flex-1 truncate">{{ item.name }}</span>
          <NavigationCount :count="item.count" />
        </Link>
      </nav>
      <p v-else class="px-6 py-2 font-sans text-xs text-light-subtle dark:text-dark-subtle">No {{ section }}</p>
    </CollapsibleContent>
  </CollapsibleRoot>
</template>

<style scoped>
/* Reka measures the content height; growing from 0 shows where the list comes from. */
.section-content[data-state='open'] {
  animation: section-open 200ms var(--ease-out-strong);
}

.section-content[data-state='closed'] {
  animation: section-close 150ms var(--ease-out-strong);
}

@keyframes section-open {
  from {
    height: 0;
    opacity: 0;
  }
  to {
    height: var(--reka-collapsible-content-height);
    opacity: 1;
  }
}

@keyframes section-close {
  from {
    height: var(--reka-collapsible-content-height);
    opacity: 1;
  }
  to {
    height: 0;
    opacity: 0;
  }
}

@media (prefers-reduced-motion: reduce) {
  .section-content[data-state='open'] {
    animation-name: motion-fade-in;
  }

  .section-content[data-state='closed'] {
    animation-name: motion-fade-out;
  }
}
</style>
