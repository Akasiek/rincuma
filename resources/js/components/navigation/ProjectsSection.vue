<script setup lang="ts">
import { Link, usePage } from '@inertiajs/vue3';
import { CollapsibleContent, CollapsibleRoot, CollapsibleTrigger } from 'reka-ui';
import { computed } from 'vue';
import NavigationCount from '@/components/navigation/NavigationCount.vue';
import { useSaveNavigation } from '@/composables/useSaveNavigation';
import IconChevronDown from '~icons/carbon/chevron-down';
import IconFolder from '~icons/carbon/folder';

const emit = defineEmits<{ navigate: [] }>();
const page = usePage();
const save = useSaveNavigation();
const projects = computed(() => page.props.navigation?.projects ?? []);
const open = computed(() => page.props.navigation?.projects_open ?? projects.value.length <= 6);
const active = computed(() => page.url.startsWith('/projects/'));

function toggle(value: boolean) {
  save(
    'sections',
    { section: 'projects', open: value },
    { projects_open: value },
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
      <IconFolder class="size-4 shrink-0" aria-hidden="true" />
      <span class="flex-1">Projects</span>
      <IconChevronDown
        :class="{ '-rotate-90': !open }"
        class="size-4 shrink-0 transition-transform duration-150 ease-(--ease-out-strong) motion-reduce:transition-none"
        aria-hidden="true"
      />
    </CollapsibleTrigger>
    <CollapsibleContent class="section-content overflow-clip [overflow-clip-margin:0.25rem]">
      <nav v-if="projects.length" aria-label="Projects" class="mt-1 space-y-1 pl-3 font-serif text-sm">
        <Link
          v-for="project in projects"
          :key="project.id"
          :href="`/projects/${project.id}`"
          :title="project.name"
          :class="{ 'bg-light-highlight-med/50 dark:bg-dark-highlight-med/50': page.url === `/projects/${project.id}` }"
          class="flex min-w-0 items-center gap-2.5 rounded-md px-3 py-2.5 hover:bg-light-highlight-med dark:hover:bg-dark-highlight-med"
          @click="emit('navigate')"
        >
          <span class="size-2.5 shrink-0 rounded-full bg-light-muted dark:bg-dark-muted" aria-hidden="true" />
          <span class="flex-1 truncate">{{ project.name }}</span>
          <NavigationCount />
        </Link>
      </nav>
      <p v-else class="px-6 py-2 font-sans text-xs text-light-subtle dark:text-dark-subtle">No projects</p>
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
  }
  to {
    height: var(--reka-collapsible-content-height);
  }
}

@keyframes section-close {
  from {
    height: var(--reka-collapsible-content-height);
  }
  to {
    height: 0;
  }
}

@media (prefers-reduced-motion: reduce) {
  .section-content[data-state] {
    animation: none;
  }
}
</style>
