<script setup lang="ts">
import { CollapsibleContent, CollapsibleRoot, CollapsibleTrigger, useToastManager } from "reka-ui";
import type { NavigationSection } from "#shared/types/navigationPreferences";

const props = defineProps<{ section: NavigationSection }>();
const emit = defineEmits<{ navigate: [] }>();
const store = useDictionariesStore();
const preferences = useNavigationPreferencesStore();
const route = useRoute();
const toast = useToastManager();
const label = computed(() => (props.section === "projects" ? "Projects" : "Tags"));
const icon = computed(() => (props.section === "projects" ? "carbon:folder" : "carbon:tag"));
const records = computed(() => {
  const values =
    props.section === "projects"
      ? store.projects.filter((project) => !project.archived_at)
      : store.tags;
  return [...values].sort(
    (left, right) => left.name.localeCompare(right.name) || left.id - right.id,
  );
});
const activeTaskCounts = useDictionaryActiveTaskCounts(props.section);
const open = computed(() => preferences.isOpen(props.section, records.value.length));
const active = computed(() => route.path.startsWith(`/${props.section}/`));

async function toggle(value: boolean) {
  try {
    await preferences.setOpen(props.section, value);
  } catch {
    toast.add({
      title: "Could not save navigation preferences",
      description: "Please try again.",
      status: "error",
    });
  }
}
</script>

<template>
  <CollapsibleRoot :open="open" @update:open="toggle">
    <CollapsibleTrigger
      :class="{ 'bg-light-highlight-med/50 dark:bg-dark-highlight-med/50': active }"
      class="flex w-full cursor-pointer items-center gap-2.5 rounded-md px-3 py-2.5 text-left font-serif text-sm hover:bg-light-highlight-med dark:hover:bg-dark-highlight-med"
    >
      <Icon :name="icon" class="size-4 shrink-0" aria-hidden="true" />
      <span class="flex-1">{{ label }}</span>
      <Icon
        name="carbon:chevron-down"
        :class="{ '-rotate-90': !open }"
        class="size-4 shrink-0 transition-transform duration-150 ease-(--ease-out-strong) motion-reduce:transition-none"
        aria-hidden="true"
      />
    </CollapsibleTrigger>
    <CollapsibleContent class="dictionary-content overflow-clip [overflow-clip-margin:0.25rem]">
      <nav v-if="records.length" :aria-label="label" class="mt-1 space-y-1 pl-3 font-serif text-sm">
        <NuxtLink
          v-for="record in records"
          :key="record.id"
          :to="`/${section}/${record.id}`"
          :title="record.name"
          class="flex min-w-0 items-center gap-2.5 rounded-md px-3 py-2.5 hover:bg-light-highlight-med dark:hover:bg-dark-highlight-med"
          exact-active-class="bg-light-highlight-med/50 dark:bg-dark-highlight-med/50"
          @click="emit('navigate')"
        >
          <span
            :style="{ backgroundColor: record.color || undefined }"
            class="size-2.5 shrink-0 rounded-full bg-light-muted dark:bg-dark-muted"
            aria-hidden="true"
          />
          <span class="flex-1 truncate">{{ record.name }}</span>
          <NavigationCount :count="activeTaskCounts.get(record.id)" />
        </NuxtLink>
      </nav>
      <p v-else class="px-6 py-2 font-sans text-xs text-light-subtle dark:text-dark-subtle">
        {{ section === "projects" ? "No projects" : "No tags" }}
      </p>
    </CollapsibleContent>
  </CollapsibleRoot>
</template>

<style scoped>
/* Reka measures the content height; growing from 0 shows where the list comes from. */
.dictionary-content[data-state="open"] {
  animation: dictionary-open 200ms var(--ease-out-strong);
}

.dictionary-content[data-state="closed"] {
  animation: dictionary-close 150ms var(--ease-out-strong);
}

@keyframes dictionary-open {
  from {
    height: 0;
    opacity: 0;
  }
  to {
    height: var(--reka-collapsible-content-height);
    opacity: 1;
  }
}

@keyframes dictionary-close {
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
  .dictionary-content[data-state="open"] {
    animation-name: motion-fade-in;
  }

  .dictionary-content[data-state="closed"] {
    animation-name: motion-fade-out;
  }
}
</style>
