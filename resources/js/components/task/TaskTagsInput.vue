<script setup lang="ts">
import { usePage } from '@inertiajs/vue3';
import { ToggleGroupItem, ToggleGroupRoot } from 'reka-ui';
import { computed } from 'vue';
import ColorDot from '@/components/dictionary/ColorDot.vue';

const model = defineModel<number[]>({ required: true });
defineProps<{ id: string; describedby?: string }>();
const page = usePage();
const tags = computed(() => page.props.sidebar?.tags ?? []);
const selected = computed(() => model.value.map(String));

function update(value: unknown) {
  model.value = Array.isArray(value) ? value.map(Number) : [];
}
</script>

<template>
  <ToggleGroupRoot
    v-if="tags.length"
    :id="id"
    :model-value="selected"
    type="multiple"
    aria-label="Tags"
    :aria-describedby="describedby"
    class="flex flex-wrap gap-1.5"
    @update:model-value="update"
  >
    <ToggleGroupItem
      v-for="tag in tags"
      :key="tag.id"
      :value="String(tag.id)"
      class="flex max-w-48 cursor-pointer items-center gap-1.5 rounded-md border-2 border-light-highlight-med px-2.5 py-1 font-sans text-xs data-[state=on]:border-light-pine data-[state=on]:bg-light-pine/10 dark:border-dark-highlight-med dark:data-[state=on]:border-dark-foam dark:data-[state=on]:bg-dark-foam/10"
    >
      <ColorDot :color="tag.color" class="size-2" />
      <span class="truncate">{{ tag.name }}</span>
    </ToggleGroupItem>
  </ToggleGroupRoot>
  <p v-else :id="id" class="font-sans text-xs text-light-subtle dark:text-dark-subtle">
    No tags yet. Add them in Settings.
  </p>
</template>
